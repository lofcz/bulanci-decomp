#include "CWeapon.h"

// !PROLOGUE BEGIN
#include "CBulanek.h"
#include "CGaming.h"
#include "CShot.h"
#include "CMina.h"
#include "CDSClassRegistry.h"
#include "_Globals.h"
#include "CDSApp.h"
#include "CDSFlxFile.h"

namespace {
    struct WeaponResources {
        uint tracks[GameDirection::Count];
        uint weaponIcon, ammoIcon;
        int pickupSound;
    };

    const WeaponResources weaponResources[CWeapon::KindCount] = {
        {{0x1010e, 0x1010f, 0x10110, 0x1010d}, CWeapon::PistolIcon, CWeapon::PistolRound, CWeapon::Silent},
        {{0x10112, 0x10113, 0x10114, 0x10111}, CWeapon::ShotgunIcon, CWeapon::ShotgunShell, CWeapon::ShotgunPickup},
        {{0x10116, 0x10117, 0x10118, 0x10115}, CWeapon::MineIcon, CWeapon::MineRound, CWeapon::MinePickup},
        {{0x1011a, 0x1011b, 0x1011c, 0x10119}, CWeapon::DetonatorIcon, 0, CWeapon::Silent},
        {{0x1011e, 0x1011f, 0x10120, 0x1011d}, CWeapon::MachineGunIcon, CWeapon::MachineGunRound, CWeapon::MachineGunPickup},
        {{0x10122, 0x10123, 0x10124, 0x10121}, CWeapon::RocketLauncherIcon, CWeapon::RocketRound, CWeapon::RocketPickup}
    };
}

const int pistolMuzzleOffsets[GameDirection::Count][2] = { {-19, 46}, {77, 25}, {17, -11}, {32, 84} };
const int shotgunMuzzleOffsets[GameDirection::Count][2] = { {-19, 47}, {77, 33}, {18, -11}, {29, 84} };
const int rocketMuzzleOffsets[GameDirection::Count][2] = { {-25, 40}, {77, 27}, {16, -17}, {26, 84} };
const int machineGunMuzzleOffsets[GameDirection::Count][2] = { {-19, 44}, {77, 33}, {19, -13}, {28, 88} };
// !PROLOGUE END

// !FUNC 0x0047bb70 BEGIN
ClassRegEntry weaponClass(CWeapon::ClassId, &objectClass, CWeapon::CreateObject);
// !FUNC 0x0047bb70 END

// !FUNC 0x0047e210 BEGIN
// !FUNC 0x0047e210 END

// !FUNC 0x00416750 BEGIN
void CWeapon::ReleaseObject() {
    player.TM_PauseAndStampClock();
    delete this;
}
// !FUNC 0x00416750 END

// !FUNC 0x00416770 BEGIN
// !FUNC 0x00416770 END

// !FUNC 0x00416780 BEGIN
void CWeapon::BeginMinePlacement() {
    player.TM_Play(false);
}

void CWeapon::BeginProjectileLaunch() {
    player.TM_Play(false);
}
// !FUNC 0x00416780 END

// !FUNC 0x004179a0 BEGIN
void CWeapon::PlaySound(int sound) {
    _Globals::TriggerSoundEffect(sound, kind, &owner->bounds);
}
// !FUNC 0x004179a0 END

// !FUNC 0x004179e0 BEGIN
void CWeapon::SetFacing(uchar direction) {
    if (player.CurrentTrack() != direction)
        player.SetCurrentTrack(direction, true);
}
// !FUNC 0x004179e0 END

// !FUNC 0x00417a00 BEGIN
void CWeapon::OnRegions(CDSImage::Raster*, int, const CDSImage::Region* regions) {
    origin = regions->position;
}
// !FUNC 0x00417a00 END

// !FUNC 0x00417a20 BEGIN
void CWeapon::StartBurst() {
    owner->DecrementWeaponAmmo();
    player.TM_Play(false);
}
// !FUNC 0x00417a20 END

// !FUNC 0x00418ef0 BEGIN
CWeapon::CWeapon() {}
// !FUNC 0x00418ef0 END

// !FUNC 0x00418f60 BEGIN
ClassRegEntry* CWeapon::GetObjectClassTable() {
    return &weaponClass;
}
// !FUNC 0x00418f60 END

// !FUNC 0x0041a710 BEGIN
void* __cdecl CWeapon::CreateObject() {
    return new CWeapon;
}
// !FUNC 0x0041a710 END

// !FUNC 0x0041bf70 BEGIN
void CWeapon::OnDirty(CDSImage::Raster*, const RECT*, uint) {
    if (owner)
        owner->CBulanek_SyncWeaponWalkFromTrack();
}
// !FUNC 0x0041bf70 END

// !FUNC 0x0041c550 BEGIN
CWeapon::~CWeapon() {
    SetImage(NULL);
}
// !FUNC 0x0041c550 END

// !FUNC 0x0041c600 BEGIN
void CWeapon::OnTrackSwitch(IDSImage*, IDSImage* replacement) {
    SetImage(replacement);
}
// !FUNC 0x0041c600 END

// !FUNC 0x0041dae0 BEGIN
// !FUNC 0x0041dae0 END

// !FUNC 0x0041bf80 BEGIN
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
// !FUNC 0x0041bf80 END

// !FUNC 0x0041dbc0 BEGIN
CWeapon::CWeapon(CBulanek* actor, uchar weaponKind, uchar direction) {
    IDSStorage* resources = dsApp->resources;
    kind = weaponKind;
    owner = NULL;
    gaming = actor->GetGaming();
    const WeaponResources& weapon = weaponResources[kind];
    CDSStreamReference<CDSFlxFile> track;
    for (int i = 0; i < GameDirection::Count; ++i) {
        track = static_cast<CDSFlxFile*>(resources->GetResource(weapon.tracks[i], 0));
        track->CloseStream();
        player.AddTrackSource(track);
        track.Clear();
    }
    weaponIcon.AssignResource(resources->GetResource(weapon.weaponIcon, 0));
    if (weapon.ammoIcon)
        ammoIcon.AssignResource(resources->GetResource(weapon.ammoIcon, 0));
    player.SetCurrentTrack(direction, false);
    SetImage(player.GetFrame());
    player.BeginCurrentTrackPlayback();
    owner = actor;
}
// !FUNC 0x0041dbc0 END

// !FUNC 0x0041ed60 BEGIN
void CWeapon::DetonatePlayerMines() {
    int total = 0;
    int detonated = 0;
    for (CDSView* view = gaming->GetEntityRoot()->GetFirstChild(); view; view = view->nextSibling()) {
        if (view->GetObjectClassTable()->id == CMina::ClassId) {
            CMina* mine = static_cast<CMina*>(view);
            if (mine->GetSource() == owner) {
                ++total;
                if (mine->ExplodeMine())
                    ++detonated;
            }
        }
    }
    if (detonated > 0) {
        player.TM_Play(false);
        if (detonated == total)
            owner->DecrementWeaponAmmo();
    }
}
// !FUNC 0x0041ed60 END

// !FUNC 0x0041fce0 BEGIN
void CWeapon::FirePistol() {
    if (owner->GetCurrentWeaponAmmo()) {
        PlaySound(PistolFire);
        player.TM_Play(false);
        owner->DecrementWeaponAmmo();
        uchar direction = owner->player.CurrentTrack();
        CGaming::ShotOrigin muzzle;
        SetMuzzlePosition(muzzle, owner, pistolMuzzleOffsets, direction);
        gaming->CGaming_AddEntity(new CShot(muzzle, gaming, direction, owner->GetSlot(), CShot::Bullet, NULL), GameLayer::ByDepth);
    } else {
        PlaySound(PistolEmpty);
    }
}
// !FUNC 0x0041fce0 END

// !FUNC 0x0041fdf0 BEGIN
void CWeapon::FireShotgun() {
    PlaySound(ShotgunFire);
    player.TM_Play(false);
    owner->DecrementWeaponAmmo();
    uchar direction = owner->player.CurrentTrack();
    CGaming::ShotOrigin muzzle;
    SetMuzzlePosition(muzzle, owner, shotgunMuzzleOffsets, direction);
    gaming->CGaming_AddEntity(new CShot(muzzle, gaming, direction, owner->GetSlot(), CShot::Buckshot, NULL), GameLayer::ByDepth);
}
// !FUNC 0x0041fdf0 END

// !FUNC 0x00420650 BEGIN
void CWeapon::DispatchAction() {
    switch (kind) {
    case Pistol: FirePistol(); break;
    case Shotgun: FireShotgun(); break;
    case Mine: BeginMinePlacement(); break;
    case Detonator: DetonatePlayerMines(); break;
    case MachineGun: StartBurst(); break;
    case RocketLauncher: BeginProjectileLaunch(); break;
    }
}
// !FUNC 0x00420650 END
