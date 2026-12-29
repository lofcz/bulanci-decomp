#include "CBitmap.h"

// !PROLOGUE BEGIN
#include "CDSClassRegistry.h"
// !PROLOGUE END
#include "CGaming.h"
#include "CObstacle.h"
#include "CShot.h"
#include "CBulanek.h"
#include "CGame.h"
#include "CWeapon.h"
#include "CDSApp.h"
#include "CDSFlxFile.h"
#include <stdlib.h>
#include <string.h>

static const int startingWeapons[4] = { 0, 1, 4, 5 };
static uint vampireTracks[4] = { 0x100c7, 0x100c9, 0x100cb, 0x100c5 };
static uint playerTracks[4] = { 0x100c6, 0x100c8, 0x100ca, 0x100c4 };

static inline int ClampSpeed(int value) {
    const int capped = value > 200 ? 200 : value;
    return 40 > capped ? 40 : capped;
}

// !FUNC 0x00418d70 BEGIN
/* 418D70-418E8B 0011B */
// src: RTTI CBulanek, factory 41A6A0.
CBulanek::CBulanek() {}
// !FUNC 0x00418d70 END

// !FUNC 0x0041e4b0 BEGIN
/* 41E4B0-41EA87 005D7 */
// Q14: as for CBitmap and CShot, the original constructor inlines the CGameView base here.
// src: reasoned from the arguments to CGaming::SpawnPlayer and the track tables at 4AF2DC.
CBulanek::CBulanek(CGame* session, uchar playerSlot, CGaming* arena, int direction,
                   int teamColor, int hits, int speedPercent, int weaponKind) {
    speedPercent = ClampSpeed(speedPercent);
    bool vampire = playerSlot >= 0x20 && playerSlot < 0x24;
    bool opponent = playerSlot >= 0x24 && playerSlot < 0x28;
    if (weaponKind < 0)
        weaponKind = startingWeapons[rand() * 4 / 32768];
    if (vampire) {
        speedPercent = 40;
        hits = 1;
        weaponKind = 4;
    }

    speed = speedPercent;
    unlimitedAmmo = playerSlot > 3;
    invisible = false;
    invulnerable = false;
    memset(zones, 0, sizeof(zones));
    if (playerSlot > 3) {
        CDSRect area(0, 0, 0, 0);
        for (int i = 0; i < 4; ++i)
            zones[i] = arena->AppendDangerZoneNode(i, &area, 0, this);
    }
    holdsSpecialPickup = false;
    deathSound = NULL;
    voice = NULL;
    extraSound = NULL;
    trackedZone = NULL;
    updatingWeapon = false;
    unknown_169 = 0;
    teleporting = false;
    game = session;
    bounds.SetOrigin(0, 0);
    collisionOffset.Set(0, 0);
    movement.Set(0, 0);
    opacity = 100;

    const uint* tracks = playerTracks;
    if (vampire)
        tracks = vampireTracks;
    CDSStreamReference<CDSFlxFile> track;
    previousWeaponImage = NULL;
    death = NULL;
    tombstone = NULL;
    previousWeaponOrigin.Set(0, 0);
    unknown_14c.Set(0, 0);
    previousFacing = direction;
    lastAttacker = 0xff;
    facingAxis = 0;
    quipIndex = playerSlot;
    hitsRemaining = hits;
    maxHits = hits;
    if (playerSlot > 3) {
        quipIndex &= 3;
        if (!quipIndex)
            quipIndex = 3;
    }
    memset(ammo, 0, sizeof(ammo));
    ammo[0] = game->GetMaxAmmoForKind(0);
    if (playerSlot > 4)
        ammo[1] = game->GetMaxAmmoForKind(1);
    score = 0;
    deathCount = 0;
    color = playerSlot > 3 ? static_cast<uchar>(rand() * 8 / 32768) : game->GetPlayerColor(playerSlot);
    if (vampire)
        color = 7;
    else if (opponent && teamColor >= 0 && teamColor <= 7)
        color = static_cast<uchar>(teamColor);

    IDSStorage* resources = static_cast<CDSApp*>(DAT_004b3b88)->resources;
    for (int i = 0; i < 4; ++i) {
        track = static_cast<CDSFlxFile*>(resources->GetResource(tracks[i], NULL));
        track->CloseStream();
        player.AddTrackSource(track);
        track.Clear();
        scoreBySlot[i] = 0;
    }

    // The weapon retains the arena before the actor is attached to its scene.
    gaming = arena;
    weapon = new CWeapon(this, static_cast<uchar>(weaponKind), static_cast<uchar>(direction));
    gaming = NULL;
    player.SetCurrentTrack(direction, 0);
    if (speedPercent != 100)
        player.TM_SetFrameDelayOverrideMs(static_cast<uint>(1.0 / (speed / 100.0) * 47.25));
    IDSImage* frame = player.GetFrame();
    collision = ViewRect(2, 25, frame->dimensions.x - 2, frame->dimensions.y);
    active = true;
    SetDepthOffset(0);
    frame->AddRef();
    image = frame;
    image->Subscribe(this);
    CGame::BuildTeamPaletteLut(static_cast<uint*>(image->GetPaletteBuffer()), color);
    player.BeginCurrentTrackPlayback();
    EnableEvents(0x200);

    const uint flags = EventSlot::Suspended | EventSlot::TrackTime | EventSlot::Repeat;
    Scheduler_RegisterEventSlot(0, game->PlayerCount() == 1 ? 150 : 500, flags);
    if (vampire) {
        Scheduler_RegisterEventSlot(3, 0, flags);
        Scheduler_RegisterEventSlot(4, 0, flags);
        Scheduler_RegisterEventSlot(5, 100, flags);
    } else if (opponent) {
        Scheduler_RegisterEventSlot(3, 0, flags);
        Scheduler_RegisterEventSlot(4, 0, flags);
    } else if (playerSlot > 3) {
        Scheduler_RegisterEventSlot(2, 0, flags);
    }
}
// !FUNC 0x0041e4b0 END

// !FUNC 0x00416510 BEGIN
// Implicit destructor and interface adjustments.
// !FUNC 0x00416510 END

// !FUNC 0x00416590 BEGIN
void CGameView::CGameView_InitGamingFields() {
    state68 = 0;
    active = 0;
    state6A = 0;
    slot = 0xff;
    gaming = 0;
}
// !FUNC 0x00416590 END

// !FUNC 0x00416480 BEGIN
/* 416480-416485 00005 */
// VC8 emits CGameView::~CGameView as a tail call to CDSView::~CDSView.
// !FUNC 0x00416480 END

// !FUNC 0x00418c60 BEGIN
/* 418C60-418D00 000A0 */
void* CGameView::CreateObject() {
    return new CGameView;
}
// !FUNC 0x00418c60 END

// !FUNC 0x00419070 BEGIN
CBitmap::CBitmap() { SetOwner(this); }
// !FUNC 0x00419070 END


// !FUNC 0x00419120 BEGIN
ClassRegEntry* CBitmap::GetObjectClassTable() {
    return &DAT_004b3818;
}
// !FUNC 0x00419120 END


// !FUNC 0x00419140 BEGIN
// Implicit destructor and interface adjustments.
// !FUNC 0x00419140 END

// !FUNC 0x00419160 BEGIN
// Implicit destructor and interface adjustments.
// !FUNC 0x00419160 END

// !FUNC 0x00419170 BEGIN
// Implicit destructor and interface adjustments.
// !FUNC 0x00419170 END

// !FUNC 0x00419180 BEGIN
// Implicit destructor and interface adjustments.
// !FUNC 0x00419180 END

// !FUNC 0x00419190 BEGIN
// Implicit destructor and interface adjustments.
// !FUNC 0x00419190 END

// !FUNC 0x0041a780 BEGIN
void* __cdecl CBitmap::CreateObject() {
    return new CBitmap;
}
// !FUNC 0x0041a780 END

// !FUNC 0x00419130 BEGIN
void CBitmap::Render() {
    DrawImage();
}
// !FUNC 0x00419130 END


// !FUNC 0x004191a0 BEGIN
CBitmap::CBitmap(int x, int y, CDSImage::Raster* source)
    : IDSBitmap(source) {
    bounds.SetOrigin(CDSImage::Point(x, y));
    SetOwner(this);
}
// !FUNC 0x004191a0 END

// !FUNC 0x00419280 BEGIN
void CBitmap::OnFrameTime(CDSImage::Raster*, uint time) {
    CGaming* game = gaming;
    if (slot == 0xff || !game || game->MissingFlags(Modal))
        return;
    game->FireBitmapEvent(this, static_cast<ushort>(time));
}
// !FUNC 0x00419280 END

// !FUNC 0x00416f60 BEGIN
CObstacle::CObstacle() {
    bounds.left = 0;
    bounds.top = 0;
    bounds.right = 0;
    bounds.bottom = 0;
}
// !FUNC 0x00416f60 END

// !FUNC 0x00416fc0 BEGIN
CObstacle::CObstacle(const RECT& rect) {
    bounds.left = 0;
    bounds.top = 0;
    bounds.right = 0;
    bounds.bottom = 0;
    collision.topLeft.x = rect.left;
    collision.topLeft.y = rect.top;
    collision.bottomRight.x = rect.right;
    collision.bottomRight.y = rect.bottom;
    active = 1;
}
// !FUNC 0x00416fc0 END

// !FUNC 0x00417030 BEGIN
CShot::CShot() {}
// !FUNC 0x00417030 END

// !FUNC 0x0041edf0 BEGIN
/* 41EDF0-41EFAB 001BB */
CShot::CShot(const CGaming::ShotOrigin& origin, CGaming* world, uchar direction, uchar owner, uchar kind, const CGaming::BulletFrameSet* custom) {
    spread = 0;
    facing = direction;
    shotType = kind;
    shooter = owner;
    sprite = world->LookupBulletFrameStrip(direction, custom, kind > 3 ? 3 : kind);
    bounds.SetOrigin(origin);
    bounds.SetSize(sprite->dimensions);
    expired = false;
    activePellets = 0x1f;
    SetDepthOffset(15);
    Scheduler_RegisterEventSlot(0, 50, EventSlot::TrackTime | EventSlot::Repeat);
    CDSRect overlap(0, 0, 0, 0);
    CGameView* target = world->SpatialQuery(bounds, bounds, &overlap, true, true);
    if (target) {
        ResolveHit(target, world);
        expired = true;
        Hide();
        Scheduler_SuspendSlot(0);
    }
    if (shotType >= 3)
        spread = rand() * 9 / 32768 - 4;
}
// !FUNC 0x0041edf0 END

// !FUNC 0x00417150 BEGIN
// Generated by VC8.
// !FUNC 0x00417150 END

// !FUNC 0x00417160 BEGIN
// Generated by VC8.
// !FUNC 0x00417160 END

// !FUNC 0x00417170 BEGIN
// Generated by VC8.
// !FUNC 0x00417170 END

// !FUNC 0x00417180 BEGIN
// Generated by VC8.
// !FUNC 0x00417180 END

// !FUNC 0x004170f0 BEGIN
// Generated by VC8.
// !FUNC 0x004170f0 END

// !FUNC 0x00417190 BEGIN
// Generated by VC8.
// !FUNC 0x00417190 END

// !FUNC 0x0041a980 BEGIN
// Generated by VC8.
// !FUNC 0x0041a980 END

// !FUNC 0x00418ed0 BEGIN
// Generated by VC8.
// !FUNC 0x00418ed0 END

// !FUNC 0x0047bd80 BEGIN
ClassRegEntry DAT_004b3818(0x800, &DAT_004b3804, CBitmap::CreateObject);
// !FUNC 0x0047bd80 END

// !FUNC 0x0047e2c0 BEGIN
// Compiler-generated cleanup for DAT_004b3818.
// !FUNC 0x0047e2c0 END

// !FUNC 0x0047bdb0 BEGIN
CDSInterfaceLink bitmapInterfaceLink(&DAT_004b3818, &DAT_004b82fc,
    CastClassInterface<CBitmap, IDSBitmap>);
// !FUNC 0x0047bdb0 END

// !FUNC 0x0047e2d0 BEGIN
// Compiler-generated cleanup for bitmapInterfaceLink.
// !FUNC 0x0047e2d0 END
