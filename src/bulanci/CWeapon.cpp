#include "CWeapon.h"
#include "GameResource.h"
#include "CBulanek.h"
#include "CGaming.h"
#include "CShot.h"
#include "CMina.h"
#include "CDSClassRegistry.h"
#include "GameSound.h"
#include "CDSApp.h"
#include "CDSFlxFile.h"

namespace {
    struct WeaponResources {
        uint tracks[GameDirection::Count];
        uint weaponIcon, ammoIcon;
        CWeapon::Sound pickupSound;
    };

    const WeaponResources weaponResources[CWeapon::KindCount] = {
        {{GameResource::PistolLeft, GameResource::PistolRight, GameResource::PistolUp, GameResource::PistolDown},
         GameResource::PistolIcon, GameResource::PistolRound, CWeapon::Silent},
        {{GameResource::ShotgunLeft, GameResource::ShotgunRight, GameResource::ShotgunUp, GameResource::ShotgunDown},
         GameResource::ShotgunIcon, GameResource::ShotgunShell, CWeapon::ShotgunPickup},
        {{GameResource::MineLeft, GameResource::MineRight, GameResource::MineUp, GameResource::MineDown},
         GameResource::MineIcon, GameResource::MineRound, CWeapon::MinePickup},
        {{GameResource::DetonatorLeft, GameResource::DetonatorRight, GameResource::DetonatorUp, GameResource::DetonatorDown},
         GameResource::DetonatorIcon, 0, CWeapon::Silent},
        {{GameResource::MachineGunLeft, GameResource::MachineGunRight, GameResource::MachineGunUp, GameResource::MachineGunDown},
         GameResource::MachineGunIcon, GameResource::MachineGunRound, CWeapon::MachineGunPickup},
        {{GameResource::RocketLauncherLeft, GameResource::RocketLauncherRight, GameResource::RocketLauncherUp, GameResource::RocketLauncherDown},
         GameResource::RocketLauncherIcon, GameResource::RocketRound, CWeapon::RocketPickup}
    };
}

const POINT
    CWeapon::pistolMuzzleOffsets[GameDirection::Count] = { { -19, 46 }, { 77, 25 }, { 17, -11 }, { 32, 84 } };
const POINT CWeapon::shotgunMuzzleOffsets[GameDirection::Count] = {
    { -19, 47 },
    { 77, 33 },
    { 18, -11 },
    { 29, 84 }
};
const POINT
    CWeapon::rocketMuzzleOffsets[GameDirection::Count] = { { -25, 40 }, { 77, 27 }, { 16, -17 }, { 26, 84 } };
const POINT CWeapon::machineGunMuzzleOffsets[GameDirection::Count] = {
    { -19, 44 },
    { 77, 33 },
    { 19, -13 },
    { 28, 88 }
};

ClassRegEntry CWeapon::classInfo(ClassId, &CDSObject::classInfo, CreateObject);

void CWeapon::ReleaseObject() {
    player.Pause();
    delete this;
}

void CWeapon::BeginMinePlacement() {
    player.Play(false);
}

void CWeapon::BeginProjectileLaunch() {
    player.Play(false);
}

void CWeapon::PlaySound(Sound sound) {
    GameSound::PlayWeaponSound(sound, kind, &owner->GetBounds());
}

void CWeapon::SetFacing(uchar direction) {
    if (player.CurrentTrack() != direction)
        player.SetCurrentTrack(direction, true);
}

void CWeapon::OnRegions(CDSImage::Raster*, int, const CDSImage::Region* regions) {
    frameAnchor = regions->position;
}

void CWeapon::StartBurst() {
    owner->DecrementWeaponAmmo();
    player.Play(false);
}

CWeapon::CWeapon() {}

ClassRegEntry* CWeapon::GetObjectClassTable() {
    return &classInfo;
}

void* __cdecl CWeapon::CreateObject() {
    return new CWeapon;
}

void CWeapon::OnDirty(CDSImage::Raster*, const RECT*, uint) {
    if (owner)
        owner->SyncWeaponFrame();
}

CWeapon::~CWeapon() {
    SetImage(NULL);
}

void CWeapon::OnTrackSwitch(IDSImage*, IDSImage* replacement) {
    SetImage(replacement);
}

void CWeapon::SetImage(CDSImage::Raster* newImage) {
    if (currentImage) {
        currentImage->Unsubscribe(this);
        currentImage = NULL;
    }
    if (newImage) {
        newImage->AddRef();
        currentImage = newImage;
        currentImage->Subscribe(this);
    }
}

CWeapon::CWeapon(CBulanek* actor, Kind weaponKind, uchar direction) {
    IDSStorage* resources = dsApp->resources;
    kind = weaponKind;
    owner = NULL;
    gaming = actor->GetGaming();
    const WeaponResources& weapon = weaponResources[kind];
    CDSReference<CDSFlxFile> track;
    for (int i = 0; i < GameDirection::Count; ++i) {
        track = resources->GetResourceAs<CDSFlxFile>(weapon.tracks[i]);
        track->CloseStream();
        player.AddTrackSource(track);
        track.Clear();
    }
    weaponIcon.AssignResource(resources->GetResource(weapon.weaponIcon, NULL));
    if (weapon.ammoIcon)
        ammoIcon.AssignResource(resources->GetResource(weapon.ammoIcon, NULL));
    player.SetCurrentTrack(direction, false);
    SetImage(player.GetFrame());
    player.ResetTrack();
    owner = actor;
}

void CWeapon::DetonatePlayerMines() {
    int total = 0;
    int detonated = 0;
    for (CDSView* view = gaming->GetEntityRoot()->GetFirstChild(); view; view = view->GetNextSibling()) {
        if (view->GetObjectClassTable()->id == CMina::ClassId) {
            CMina* mine = static_cast<CMina*>(view);
            if (mine->WasPlacedBy(owner)) {
                ++total;
                if (mine->ExplodeMine())
                    ++detonated;
            }
        }
    }
    if (detonated > 0) {
        player.Play(false);
        if (detonated == total)
            owner->DecrementWeaponAmmo();
    }
}

void CWeapon::FirePistol() {
    if (owner->GetCurrentWeaponAmmo()) {
        PlaySound(PistolFire);
        player.Play(false);
        owner->DecrementWeaponAmmo();
        uchar direction = owner->GetFacing();
        POINT muzzle;
        SetMuzzlePosition(muzzle, owner, pistolMuzzleOffsets, direction);
        gaming->AddEntity(
            new CShot(muzzle, gaming, direction, owner->GetSlot(), CShot::Bullet, NULL), GameLayer::ByDepth);
    } else {
        PlaySound(PistolEmpty);
    }
}

void CWeapon::FireShotgun() {
    PlaySound(ShotgunFire);
    player.Play(false);
    owner->DecrementWeaponAmmo();
    uchar direction = owner->GetFacing();
    POINT muzzle;
    SetMuzzlePosition(muzzle, owner, shotgunMuzzleOffsets, direction);
    gaming->AddEntity(
        new CShot(muzzle, gaming, direction, owner->GetSlot(), CShot::Buckshot, NULL), GameLayer::ByDepth);
}

void CWeapon::DispatchAction() {
    switch (kind) {
    case Pistol:
        FirePistol();
        break;
    case Shotgun:
        FireShotgun();
        break;
    case Mine:
        BeginMinePlacement();
        break;
    case Detonator:
        DetonatePlayerMines();
        break;
    case MachineGun:
        StartBurst();
        break;
    case RocketLauncher:
        BeginProjectileLaunch();
        break;
    }
}
