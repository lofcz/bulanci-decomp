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
        uint tracks[4];
        uint primaryImage, secondaryImage;
        int unknown18;
    };

    const WeaponResources weaponResources[] = {
        {{0x1010e, 0x1010f, 0x10110, 0x1010d}, 0x100ac, 0x1006c, -1},
        {{0x10112, 0x10113, 0x10114, 0x10111}, 0x100a9, 0x100a0, 15},
        {{0x10116, 0x10117, 0x10118, 0x10115}, 0x100aa, 0x100a3,  0},
        {{0x1011a, 0x1011b, 0x1011c, 0x10119}, 0x100ab, 0,       -1},
        {{0x1011e, 0x1011f, 0x10120, 0x1011d}, 0x100a8, 0x100a2,  2},
        {{0x10122, 0x10123, 0x10124, 0x10121}, 0x100a7, 0x100a1,  5}
    };
}

// Pistol and shotgun muzzle offsets in left, right, up, down order.
const int DAT_00482928[4][2] = { {-19, 46}, {77, 25}, {17, -11}, {32, 84} };
const int DAT_00482948[4][2] = { {-19, 47}, {77, 33}, {18, -11}, {29, 84} };

static inline void SetRaster(CDSImage::RasterRef& current, CDSImage::Raster* next) {
    if (next)
        next->AddRef();
    current = next;
}

// Q14: pistol and shotgun read the vertical offset before computing the muzzle's x coordinate.
static inline void SetMuzzlePosition(CGaming::ShotOrigin& muzzle, const CBulanek* owner,
                                     const int (&offsets)[4][2], uchar direction) {
    const int offsetY = offsets[direction][1];
    const int x = owner->GetBounds().left + offsets[direction][0];
    const CDSRect& area = owner->GetBounds();
    muzzle.x = x;
    muzzle.y = area.top + offsetY;
}

// Projectile origin offsets for the remaining two ranged weapon kinds.
const int DAT_004829b0[4][2] = { {-25, 40}, {77, 27}, {16, -17}, {26, 84} };
const int DAT_004829d0[4][2] = { {-19, 44}, {77, 33}, {19, -13}, {28, 88} };
// !PROLOGUE END

// !FUNC 0x0047bb70 BEGIN
/* 47BB70-47BB95 00025 */
// src: reasoned from the class ID and factory registered at 47BB70.
ClassRegEntry weaponClass(0x7eb, &DAT_004b7bfc, CWeapon::CreateObject);
// !FUNC 0x0047bb70 END

// !FUNC 0x0047e210 BEGIN
/* 47E210-47E211 00001 */
// Compiler-generated cleanup for weaponClass.
// !FUNC 0x0047e210 END

// !FUNC 0x00416750 BEGIN
/* 416750-41676C 0001C */
// src: RTTI CWeapon, vtable 481EF4.
void CWeapon::ReleaseObject() {
    player.TM_PauseAndStampClock();
    delete this;
}
// !FUNC 0x00416750 END

// !FUNC 0x00416770 BEGIN
/* 416770-416773 00003 */
// src: RTTI CWeapon, the ODSImage movement callback at 481ED8 uses the inline default.
// !FUNC 0x00416770 END

// !FUNC 0x00416780 BEGIN
/* 416780-41678B 0000B */
// src: reasoned from the two distinct dispatch jumps at 42066A and 420679.
// The linker folds these starts. Frame zero places a mine at 421310
// or launches a projectile at 421490.
void CWeapon::BeginMinePlacement() {
    player.TM_Play(0);
}

void CWeapon::BeginProjectileLaunch() {
    player.TM_Play(0);
}
// !FUNC 0x00416780 END

// !FUNC 0x004179a0 BEGIN
/* 4179A0-4179BC 0001C */
// src: reasoned from the firing and empty-weapon sounds in 41FCE0.
void CWeapon::PlaySound(int sound) {
    _Globals::TriggerSoundEffect(sound, kind, &owner->bounds);
}
// !FUNC 0x004179a0 END

// !FUNC 0x004179e0 BEGIN
/* 4179E0-4179F8 00018 */
// src: reasoned from the paired actor and weapon direction change at 419802.
void CWeapon::SetFacing(uchar direction) {
    if (player.CurrentTrack() != direction)
        player.SetCurrentTrack(direction, 1);
}
// !FUNC 0x004179e0 END

// !FUNC 0x00417a00 BEGIN
/* 417A00-417A13 00013 */
// src: RTTI ODSImage, slot at 481EE0 receives regions from 436EB0.
void CWeapon::OnRegions(CDSImage::Raster*, int, const CDSImage::Region* regions) {
    origin = regions->position;
}
// !FUNC 0x00417a00 END

// !FUNC 0x00417a20 BEGIN
/* 417A20-417A37 00017 */
// src: reasoned from the burst shots emitted in 4212B0.
void CWeapon::StartBurst() {
    owner->DecrementWeaponAmmo();
    player.TM_Play(0);
}
// !FUNC 0x00417a20 END

// !FUNC 0x00418ef0 BEGIN
/* 418EF0-418F5E 0006E */
// src: RTTI CWeapon, factory 41A710.
CWeapon::CWeapon() {}
// !FUNC 0x00418ef0 END

// !FUNC 0x00418f60 BEGIN
/* 418F60-418F66 00006 */
// src: RTTI CWeapon, vtable 481EEC.
ClassRegEntry* CWeapon::GetObjectClassTable() {
    return &weaponClass;
}
// !FUNC 0x00418f60 END

// !FUNC 0x0041a710 BEGIN
/* 41A710-41A774 00064 */
// src: reasoned from the class registration at 47BB70 and allocation of 70h.
void* __cdecl CWeapon::CreateObject() {
    return new CWeapon;
}
// !FUNC 0x0041a710 END

// !FUNC 0x0041bf70 BEGIN
/* 41BF70-41BF7F 0000F */
// src: RTTI ODSImage, slot at 481ED4 receives dirty areas from 436E40.
void CWeapon::OnDirty(CDSImage::Raster*, const RECT*, uint) {
    if (owner)
        owner->CBulanek_SyncWeaponWalkFromTrack();
}
// !FUNC 0x0041bf70 END

// !FUNC 0x0041c550 BEGIN
/* 41C550-41C5F1 000A1 */
// src: RTTI CWeapon, the image references loaded at 41DCCD and 41DD05 release in reverse order.
CWeapon::~CWeapon() {
    SetImage(NULL);
}
// !FUNC 0x0041c550 END

// !FUNC 0x0041c600 BEGIN
/* 41C600-41C610 00010 */
// src: RTTI ODSImage, slot at 481EDC replaces the observed image.
void CWeapon::OnTrackSwitch(IDSImage*, IDSImage* replacement) {
    SetImage(replacement);
}
// !FUNC 0x0041c600 END

// !FUNC 0x0041dae0 BEGIN
/* 41DAE0-41DAFE 0001E */
// Generated by the virtual destructor.
// !FUNC 0x0041dae0 END

// !FUNC 0x004212b0 BEGIN
/* 4212B0-4215AD 002FD */
// src: reasoned from the animation frame notifications and the mine and projectile constructors.
void CWeapon::OnFrameTime(CDSImage::Raster*, uint time) {
    bool teleported = false;
    CGaming::ShotOrigin muzzle;
    if (kind == 2 && ushort(time) == 0) {
        gaming->CGaming_AddEntity(new CMina(owner), 1);
        owner->DecrementWeaponAmmo();
        if (owner->GetSlot() > 3) {
            owner->TeleportTo(-1, -1, false);
            teleported = true;
        }
    }
    if (kind == 4 && ushort(time) < 0xffff) {
        uchar direction = owner->player.CurrentTrack();
        muzzle.x = owner->bounds.left + DAT_004829d0[direction][0];
        muzzle.y = owner->bounds.top + DAT_004829d0[direction][1];
        gaming->CGaming_AddEntity(new CShot(muzzle, gaming, direction, owner->GetSlot(), uchar(ushort(time) + 3), NULL), 1);
        PlaySound(ushort(time) < 3 ? 3 : 4);
    }
    if (kind == 5 && ushort(time) == 0) {
        owner->DecrementWeaponAmmo();
        uchar direction = owner->player.CurrentTrack();
        muzzle.x = owner->bounds.left + DAT_004829b0[direction][0];
        muzzle.y = owner->bounds.top + DAT_004829b0[direction][1];
        gaming->CGaming_AddEntity(new CShot(muzzle, gaming, direction, owner->GetSlot(), 2, NULL), 1);
        PlaySound(7);
    } else if (ushort(time) == 0xffff) {
        if (kind > 0 && !owner->GetAmmoForKind(kind) && !gaming->MissingFlags(0x10)) {
            if (owner->IsLocalPlayer())
                owner->PostEvent(0x200, 0xd9, kind, 0);
            if (owner->holdsSpecialPickup) {
                gaming->SpawnSpecialPickupIfAllowed(false);
                owner->holdsSpecialPickup = false;
            }
        }
        if (owner->GetSlot() > 3 && !teleported) {
            if (owner->IsVampireSlot() || owner->IsScriptOpponentSlot())
                owner->TryBotRandomAction();
            else if (_Globals::RandomRange(0, 99) < 40)
                owner->TeleportTo(-1, -1, false);
        }
    }
}
// !FUNC 0x004212b0 END

// !FUNC 0x0041bf80 BEGIN
/* 41BF80-41C003 00083 */
// src: reasoned from 41DD42 and the ODSImage subscription at 41BFF8.
void CWeapon::SetImage(CDSImage::Raster* newImage) {
    if (currentImage.image) {
        currentImage->Unsubscribe(this);
        SetRaster(currentImage, NULL);
    }
    if (newImage) {
        SetRaster(currentImage, newImage);
        currentImage->Subscribe(this);
    }
}
// !FUNC 0x0041bf80 END

// !FUNC 0x0041dbc0 BEGIN
/* 41DBC0-41DD6D 001AD */
// src: reasoned from the four tracks and two optional image resources at 482820.
CWeapon::CWeapon(CBulanek* owner, uchar kind, uchar direction) {
    IDSStorage* resources = static_cast<CDSApp*>(DAT_004b3b88)->resources;
    this->kind = kind;
    this->owner = 0;
    gaming = owner->GetGaming();
    const WeaponResources& weapon = weaponResources[kind];
    CDSStreamReference<CDSFlxFile> track;
    for (int i = 0; i < 4; ++i) {
        track = static_cast<CDSFlxFile*>(resources->GetResource(weapon.tracks[i], 0));
        track->CloseStream();
        player.AddTrackSource(track);
        track.Clear();
    }
    primaryImage.AssignResource(resources->GetResource(weapon.primaryImage, 0));
    if (weapon.secondaryImage)
        secondaryImage.AssignResource(resources->GetResource(weapon.secondaryImage, 0));
    player.SetCurrentTrack(direction, 0);
    SetImage(player.GetFrame());
    player.BeginCurrentTrackPlayback();
    this->owner = owner;
}
// !FUNC 0x0041dbc0 END

// !FUNC 0x0041ed60 BEGIN
/* 41ED60-41EDE7 00087 */
// src: reasoned from the mine class ID, its source actor and the 41E070 call.
void CWeapon::DetonatePlayerMines() {
    int total = 0;
    int detonated = 0;
    for (CDSView* view = gaming->GetEntityRoot()->GetFirstChild(); view; view = view->nextSibling()) {
        if (view->GetObjectClassTable()->id == 0x816) {
            CMina* mine = static_cast<CMina*>(view);
            if (mine->GetSource() == owner) {
                ++total;
                if (mine->ExplodeMine())
                    ++detonated;
            }
        }
    }
    if (detonated > 0) {
        player.TM_Play(0);
        if (detonated == total)
            owner->DecrementWeaponAmmo();
    }
}
// !FUNC 0x0041ed60 END

// !FUNC 0x0041fce0 BEGIN
/* 41FCE0-41FDE4 00104 */
// src: reasoned from the ammunition check and type-0 shot at 41FD9D.
void CWeapon::FirePistol() {
    if (owner->GetCurrentWeaponAmmo()) {
        PlaySound(0x15);
        player.TM_Play(0);
        owner->DecrementWeaponAmmo();
        uchar direction = owner->player.CurrentTrack();
        CGaming::ShotOrigin muzzle;
        SetMuzzlePosition(muzzle, owner, DAT_00482928, direction);
        gaming->CGaming_AddEntity(new CShot(muzzle, gaming, direction, owner->GetSlot(), 0, NULL), 1);
    } else {
        PlaySound(0x13);
    }
}
// !FUNC 0x0041fce0 END

// !FUNC 0x0041fdf0 BEGIN
/* 41FDF0-41FEC9 000D9 */
// src: reasoned from the type-1 shot at 41FE9B and five pellets in 417BD0.
void CWeapon::FireShotgun() {
    PlaySound(0xd);
    player.TM_Play(0);
    owner->DecrementWeaponAmmo();
    uchar direction = owner->player.CurrentTrack();
    CGaming::ShotOrigin muzzle;
    SetMuzzlePosition(muzzle, owner, DAT_00482948, direction);
    gaming->CGaming_AddEntity(new CShot(muzzle, gaming, direction, owner->GetSlot(), 1, NULL), 1);
}
// !FUNC 0x0041fdf0 END

// !FUNC 0x00420650 BEGIN
/* 420650-420698 00048 */
// src: reasoned from the weapon action table at 420680.
void CWeapon::DispatchAction() {
    switch (kind) {
    case 0: FirePistol(); break;
    case 1: FireShotgun(); break;
    case 2: BeginMinePlacement(); break;
    case 3: DetonatePlayerMines(); break;
    case 4: StartBurst(); break;
    case 5: BeginProjectileLaunch(); break;
    }
}
// !FUNC 0x00420650 END

