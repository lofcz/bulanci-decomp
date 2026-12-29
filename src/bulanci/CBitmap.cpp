#include "CBitmap.h"
#include "CDSClassRegistry.h"
#include "CGaming.h"
#include "CObstacle.h"
#include "CShot.h"
#include "CMina.h"
#include "_Globals.h"
#include "CBulanek.h"
#include "CGame.h"
#include "CWeapon.h"
#include "CDSApp.h"
#include "CDSFlxFile.h"
#include <stdlib.h>
#include <string.h>

enum {
    MinSpeedPercent = 40, MaxSpeedPercent = 200,
    TeamColors = 8, VampireColor = 7,
    StartingWeaponCount = 4, SoloReloadStepMs = 150, MultiplayerReloadStepMs = 500,
    FadeStepMs = 100, CollisionInset = 2, CollisionTop = 25
};
static const int startingWeapons[StartingWeaponCount] = {
    CWeapon::Pistol, CWeapon::Shotgun, CWeapon::MachineGun, CWeapon::RocketLauncher
};
static uint vampireTracks[GameDirection::Count] = { 0x100c7, 0x100c9, 0x100cb, 0x100c5 };
static uint playerTracks[GameDirection::Count] = { 0x100c6, 0x100c8, 0x100ca, 0x100c4 };

static inline int ClampSpeed(int value) {
    const int capped = value > MaxSpeedPercent ? MaxSpeedPercent : value;
    return MinSpeedPercent > capped ? MinSpeedPercent : capped;
}

uchar CBulanek::GetAmmoForKind(uchar kind) const {
    return ammo[kind];
}

CBulanek::CBulanek() {}

CBulanek::~CBulanek() {
    ReleaseAudioPlayerRef(deathSound);
    ReleaseAudioPlayerRef(hitQuip);
    ReleaseAudioPlayerRef(delayedQuip);
    image->Unsubscribe(this);
    weapon->ReleaseObject();
}

CBulanek::CBulanek(CGame* session, uchar playerSlot, CGaming* arena, int direction,
                   int teamColor, int hits, int speedPercent, int weaponKind) {
    speedPercent = ClampSpeed(speedPercent);
    const bool vampire = playerSlot >= GameSlot::Vampire && playerSlot < GameSlot::Opponent;
    const bool opponent = playerSlot >= GameSlot::Opponent &&
        playerSlot < GameSlot::Opponent + GameSlot::PlayerCount;
    if (weaponKind < 0)
        weaponKind = startingWeapons[rand() * StartingWeaponCount / (RAND_MAX + 1)];
    if (vampire) {
        speedPercent = MinSpeedPercent;
        hits = 1;
        weaponKind = CWeapon::MachineGun;
    }

    speed = speedPercent;
    unlimitedAmmo = playerSlot > GameSlot::LastPlayer;
    invisible = false;
    invulnerable = false;
    memset(zones, 0, sizeof(zones));
    if (playerSlot > GameSlot::LastPlayer) {
        CDSRect area(0, 0, 0, 0);
        for (int i = 0; i < GameDirection::Count; ++i)
            zones[i] = arena->AppendDangerZoneNode(i, &area, 0, this);
    }
    holdsSpecialPickup = false;
    deathSound = NULL;
    hitQuip = NULL;
    delayedQuip = NULL;
    trackedZone = NULL;
    updatingWeapon = false;
    reserved = 0;
    teleporting = false;
    game = session;
    bounds.SetOrigin(0, 0);
    collisionOffset.Set(0, 0);
    movement.Set(0, 0);
    opacity = FullOpacityPercent;

    const uint* tracks = playerTracks;
    if (vampire)
        tracks = vampireTracks;
    CDSStreamReference<CDSFlxFile> track;
    previousWeaponImage = NULL;
    death = NULL;
    risingGhost = NULL;
    previousWeaponOrigin.Set(0, 0);
    reservedPoint.Set(0, 0);
    previousFacing = direction;
    lastAttacker = GameSlot::None;
    facingAxis = 0;
    quipIndex = playerSlot;
    hitsRemaining = hits;
    maxHits = hits;
    if (playerSlot > GameSlot::LastPlayer) {
        quipIndex &= GameSlot::LastPlayer;
        if (!quipIndex)
            quipIndex = GameSlot::LastPlayer;
    }
    memset(ammo, 0, sizeof(ammo));
    ammo[CWeapon::Pistol] = game->GetMaxAmmoForKind(CWeapon::Pistol);
    if (playerSlot > GameSlot::PlayerCount)
        ammo[CWeapon::Shotgun] = game->GetMaxAmmoForKind(CWeapon::Shotgun);
    score = 0;
    deathCount = 0;
    color = playerSlot > GameSlot::LastPlayer
        ? static_cast<uchar>(rand() * TeamColors / (RAND_MAX + 1))
        : game->GetPlayerColor(playerSlot);
    if (vampire)
        color = VampireColor;
    else if (opponent && teamColor >= 0 && teamColor < TeamColors)
        color = static_cast<uchar>(teamColor);

    IDSStorage* resources = dsApp->resources;
    for (int i = 0; i < GameDirection::Count; ++i) {
        track = static_cast<CDSFlxFile*>(resources->GetResource(tracks[i], NULL));
        track->CloseStream();
        player.AddTrackSource(track);
        track.Clear();
        scoreBySlot[i] = 0;
    }

    gaming = arena;
    weapon = new CWeapon(this, static_cast<uchar>(weaponKind), static_cast<uchar>(direction));
    gaming = NULL;
    player.SetCurrentTrack(direction, false);
    if (speedPercent != NormalSpeedPercent)
        player.TM_SetFrameDelayOverrideMs(static_cast<uint>(ScaledDelayMs(47.25)));
    IDSImage* frame = player.GetFrame();
    collision = ViewRect(CollisionInset, CollisionTop, frame->dimensions.x - CollisionInset, frame->dimensions.y);
    active = true;
    SetDepthOffset(0);
    frame->AddRef();
    image = frame;
    image->Subscribe(this);
    CGame::BuildTeamPaletteLut(static_cast<uint*>(image->GetPaletteBuffer()), color);
    player.BeginCurrentTrackPlayback();
    EnableEvents(CDSEventRecord::Notify);

    const uint flags = EventSlot::Suspended | EventSlot::TrackTime | EventSlot::Repeat;
    Scheduler_RegisterEventSlot(ReloadTimer, game->PlayerCount() == 1 ? SoloReloadStepMs : MultiplayerReloadStepMs, flags);
    if (vampire) {
        Scheduler_RegisterEventSlot(WanderTimer, 0, flags);
        Scheduler_RegisterEventSlot(AimTimer, 0, flags);
        Scheduler_RegisterEventSlot(FadeTimer, FadeStepMs, flags);
    } else if (opponent) {
        Scheduler_RegisterEventSlot(WanderTimer, 0, flags);
        Scheduler_RegisterEventSlot(AimTimer, 0, flags);
    } else if (playerSlot > GameSlot::LastPlayer) {
        Scheduler_RegisterEventSlot(TeleportTimer, 0, flags);
    }
}

void CGameView::CGameView_InitGamingFields() {
    depthSorted = false;
    active = false;
    fireThrough = false;
    slot = GameSlot::None;
    gaming = NULL;
}

void* CGameView::CreateObject() {
    return new CGameView;
}

CBitmap::CBitmap() {
    SetOwner(this);
}

ClassRegEntry* CBitmap::GetObjectClassTable() {
    return &bitmapClass;
}

void* __cdecl CBitmap::CreateObject() {
    return new CBitmap;
}

void CBitmap::Render() {
    DrawImage();
}

CBitmap::CBitmap(int x, int y, CDSImage::Raster* source)
    : IDSBitmap(source) {
    bounds.SetOrigin(x, y);
    SetOwner(this);
}

void CBitmap::OnFrameTime(CDSImage::Raster*, ushort time) {
    CGaming* arena = gaming;
    if (slot == GameSlot::None || !arena || arena->MissingFlags(Modal))
        return;
    arena->FireBitmapEvent(this, time);
}

CObstacle::CObstacle() {
    bounds.SetOrigin(0, 0);
    bounds.SetCorner(0, 0);
}

CObstacle::CObstacle(const RECT& rect) {
    bounds.SetOrigin(0, 0);
    bounds.SetCorner(0, 0);
    collision = rect;
    active = true;
}

CShot::CShot() {}

CShot::CShot(const CGaming::ShotOrigin& origin, CGaming* world, uchar direction,
             uchar owner, uchar kind, const CGaming::BulletFrameSet* custom) {
    enum { FlightStepMs = 50, ShotDepth = 15, MaxSpread = 4 };
    spread = 0;
    facing = direction;
    shotType = kind;
    shooter = owner;
    sprite = world->LookupBulletFrameStrip(direction, custom, kind > Burst ? Burst : kind);
    bounds.SetOrigin(origin);
    bounds.SetSize(sprite->dimensions);
    expired = false;
    activePellets = (1 << PelletCount) - 1;
    SetDepthOffset(ShotDepth);
    Scheduler_RegisterEventSlot(FlightTimer, FlightStepMs, EventSlot::TrackTime | EventSlot::Repeat);
    CDSRect overlap(0, 0, 0, 0);
    CGameView* target = world->SpatialQuery(bounds, bounds, &overlap, true, true);
    if (target) {
        ResolveHit(target, world);
        expired = true;
        Hide();
        Scheduler_SuspendSlot(FlightTimer);
    }
    if (shotType >= Burst)
        spread = rand() * (2 * MaxSpread + 1) / (RAND_MAX + 1) - MaxSpread;
}

void CWeapon::OnFrameTime(CDSImage::Raster*, ushort time) {
    enum { BurstEndFrame = 3, TeleportChance = 40 };
    bool teleported = false;
    CGaming::ShotOrigin muzzle;
    if (kind == Mine && time == 0) {
        gaming->CGaming_AddEntity(new CMina(owner), GameLayer::ByDepth);
        owner->DecrementWeaponAmmo();
        if (owner->GetSlot() > GameSlot::LastPlayer) {
            owner->TeleportTo(-1, -1, false);
            teleported = true;
        }
    }
    if (kind == MachineGun && time < EndOfTrack) {
        uchar direction = owner->GetFacing();
        SetMuzzlePosition(muzzle, owner, machineGunMuzzleOffsets, direction);
        gaming->CGaming_AddEntity(
            new CShot(muzzle, gaming, direction, owner->GetSlot(),
                      static_cast<uchar>(time + CShot::Burst), NULL), GameLayer::ByDepth);
        PlaySound(time < BurstEndFrame ? MachineGunFire : MachineGunEnd);
    }
    if (kind == RocketLauncher && time == 0) {
        owner->DecrementWeaponAmmo();
        uchar direction = owner->GetFacing();
        SetMuzzlePosition(muzzle, owner, rocketMuzzleOffsets, direction);
        gaming->CGaming_AddEntity(
            new CShot(muzzle, gaming, direction, owner->GetSlot(), CShot::Rocket, NULL),
            GameLayer::ByDepth);
        PlaySound(RocketFire);
    } else if (time == EndOfTrack) {
        if (kind > Pistol && !owner->GetAmmoForKind(kind) && !gaming->MissingFlags(CDSView::Modal)) {
            if (owner->IsLocalPlayer())
                owner->PostEvent(CDSEventRecord::Notify, GameEvent::SyncWeapon, kind, 0);
            if (owner->holdsSpecialPickup) {
                gaming->SpawnSpecialPickupIfAllowed(false);
                owner->holdsSpecialPickup = false;
            }
        }
        if (owner->GetSlot() > GameSlot::LastPlayer && !teleported) {
            CBulanek* bot = owner;
            const bool special = bot->IsVampireSlot() || bot->IsScriptOpponentSlot();
            if (special)
                bot->TryBotRandomAction();
            else if (_Globals::RandomRange(0, 99) < TeleportChance)
                owner->TeleportTo(-1, -1, false);
        }
    }
}

ClassRegEntry bitmapClass(CBitmap::ClassId, &gameViewClass, CBitmap::CreateObject);

CDSInterfaceLink bitmapInterfaceLink(&bitmapClass, &bitmapInterface,
    CastClassInterface<CBitmap, IDSBitmap>);
