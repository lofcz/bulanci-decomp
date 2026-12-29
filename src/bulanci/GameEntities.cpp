#include "CBitmap.h"
#include "GameResource.h"
#include "GameSound.h"
#include "CDSClassRegistry.h"
#include "CGaming.h"
#include "CAnim.h"
#include "CObstacle.h"
#include "CShot.h"
#include "CMina.h"
#include "CBulanek.h"
#include "CGame.h"
#include "CWeapon.h"
#include "CDSApp.h"
#include "CDSFlxFile.h"
#include "CLevelScript.h"
#include "CBulanci.h"
#include "DSRandom.h"
#include <string.h>

enum {
    MinSpeedPercent = 40, MaxSpeedPercent = 200,
    StartingWeaponCount = 4, SoloReloadStepMs = 150, MultiplayerReloadStepMs = 500,
    FadeStepMs = 100, CollisionInset = 2, CollisionTop = 25
};
static const int startingWeapons[StartingWeaponCount] = {
    CWeapon::Pistol, CWeapon::Shotgun, CWeapon::MachineGun, CWeapon::RocketLauncher
};
static uint vampireTracks[GameDirection::Count] = {
    GameResource::VampireLeft, GameResource::VampireRight, GameResource::VampireUp, GameResource::VampireDown
};
static uint playerTracks[GameDirection::Count] = {
    GameResource::PlayerLeft, GameResource::PlayerRight, GameResource::PlayerUp, GameResource::PlayerDown
};

static const uint pickupAnimationIds[CWeapon::KindCount] = {
    GameResource::None, GameResource::ShotgunPickup, GameResource::MinePickup,
    GameResource::None, GameResource::MachineGunPickup, GameResource::RocketLauncherPickup
};

static inline int ClampSpeed(int value) {
    const int capped = value > MaxSpeedPercent ? MaxSpeedPercent : value;
    return MinSpeedPercent > capped ? MinSpeedPercent : capped;
}

CGameView* CGaming::FindEntity(uchar slot) {
    return slot < GameSlot::Count ? objects[slot] : NULL;
}

void CGaming::DestroyObjectAtSlot(uchar slot) {
    if (slot != GameSlot::None) {
        CGameView* entity = FindEntity(slot);
        if (entity)
            DestroyEntity(entity);
    }
}

void CGaming::SetInsertLayer(GameLayer::Type layer) {
    insertLayer = layer;
}

void CGaming::InsertOpponent(int color, int hits, int speedPercent, int weapon) {
    int count = CountScriptOpponents();
    if (count < GameSlot::PlayerCount) {
        SetInsertLayer(GameLayer::ByDepth);
        SpawnPlayer(static_cast<uchar>(GameSlot::Opponent + count), color, hits, speedPercent, weapon);
    }
}

CGameView* CGaming::CreatePickup(uchar kind, uchar slot) {
    CAnim* animation;
    CreateAnimation(&animation, pickupAnimationIds[kind], false);
    CGameView* pickup = animation;
    pickup->SetPickupKind(kind);
    RegisterObjectAtSlot(pickup, slot);
    return pickup;
}

void CGaming::PlaceWorldPickup(uchar kind, uchar slot, const CDSImage::Point& position) {
    DestroyObjectAtSlot(slot);
    CGameView* pickup = CreatePickup(kind, slot);
    pickup->SetPosition(position.x, position.y);
    AddEntity(pickup, GameLayer::ByDepth);
}

void CGaming::PlaceSpecialPickup(const CDSImage::Point& position) {
    PlaceWorldPickup(CWeapon::Shotgun, GameSlot::Pickup, position);
}

static inline bool FindPickupSlot(CGaming* gaming, uchar& slot) {
    for (slot = GameSlot::Pickup + 1; slot < GameSlot::Pickup + GameSlot::PickupCount; ++slot) {
        if (!gaming->FindEntity(slot))
            return true;
    }
    return false;
}

void CGaming::SpawnPickupAndBroadcast(uchar kind) {
    uchar slot = GameSlot::Pickup;
    if (kind != CWeapon::Shotgun && !FindPickupSlot(this, slot))
        return;

    CGameView* pickup = CreatePickup(kind, slot);
    RegisterEntity(pickup);
    if (kind == CWeapon::Shotgun)
        game->SendSpecialPickupSpawn(&pickup->GetBounds());
    else
        game->SendPickupSpawn(kind, slot, &pickup->GetBounds());
}

void CGaming::SpawnRandomPickup() {
    if (game->IsHost()) {
        enum { PickupWeight = 25 };
        int count = weaponCount;
        uchar kind = static_cast<uchar>(
            DSRandom::Below(count * PickupWeight - PickupWeight) / PickupWeight + CWeapon::Shotgun);
        if (kind >= CWeapon::Detonator)
            ++kind;
        if (kind == CWeapon::Shotgun && FindEntity(GameSlot::Pickup))
            kind = CWeapon::MachineGun;
        if (kind < weaponCount)
            SpawnPickupAndBroadcast(kind);
    }
}

int CLevelScript::OpSetInsertMode(CDSScript* script) {
    GameLayer::Type layer = static_cast<GameLayer::Type>(script->ReadByteExpr());
    AsLevel(script)->gaming->SetInsertLayer(layer);
    return layer;
}

inline void CLevelScript::ReadShot(POINT& position, uchar& direction, uchar& slot, uchar& flags) {
    position.x = ReadSubExpr();
    position.y = ReadSubExpr();
    direction = ReadByteExpr();
    slot = ReadByteExpr();
    flags = ReadByteExpr();
}

inline void CLevelScript::SpawnShot(const POINT& position, uchar direction, uchar slot, uchar flags,
                                    const CDSCollection* frames) {
    const RECT* source = slot < GameSlot::None ? &gaming->FindEntity(slot)->GetBounds() : NULL;
    gaming->SpawnBulletAndPlaySound(position, direction, slot, flags, source, frames);
}

int CLevelScript::OpFireShot(CDSScript* script) {
    CLevelScript* level = AsLevel(script);
    POINT position;
    uchar direction, slot, flags;
    level->ReadShot(position, direction, slot, flags);
    level->SpawnShot(position, direction, slot, flags);
    return 0;
}

int CLevelScript::OpFireShotEx(CDSScript* script) {
    CLevelScript* level = AsLevel(script);
    POINT position;
    uchar direction, slot, flags;
    level->ReadShot(position, direction, slot, flags);
    const CDSCollection* frames = script->ReadPointer<const CDSCollection>();
    level->SpawnShot(position, direction, slot, flags, frames);
    return 0;
}

uchar CBulanek::GetAmmoForKind(uchar kind) const {
    return ammo[kind];
}

bool CBulanek::IsSpecialSlot() const {
    return IsVampireSlot() || IsScriptOpponentSlot();
}

CBulanek::CBulanek() {}

CBulanek::~CBulanek() {
    GameSound::StopAndDetach(deathSound);
    GameSound::StopAndDetach(hitQuip);
    GameSound::StopAndDetach(delayedQuip);
    image->Unsubscribe(this);
    weapon->ReleaseObject();
}

CBulanek::CBulanek(CGame* session, uchar playerSlot, CGaming* arena, int direction, int teamColor, int hits,
                   int speedPercent, int weaponKind) {
    speedPercent = ClampSpeed(speedPercent);
    const bool vampire = playerSlot >= GameSlot::Vampire && playerSlot < GameSlot::Opponent;
    const bool opponent =
        playerSlot >= GameSlot::Opponent && playerSlot < GameSlot::Opponent + GameSlot::PlayerCount;
    if (weaponKind < 0)
        weaponKind = startingWeapons[DSRandom::Below(StartingWeaponCount)];
    if (vampire) {
        speedPercent = MinSpeedPercent;
        hits = 1;
        weaponKind = CWeapon::MachineGun;
    }

    this->speedPercent = speedPercent;
    unlimitedAmmo = playerSlot > GameSlot::LastPlayer;
    invisible = false;
    invulnerable = false;
    memset(zones, 0, sizeof(zones));
    if (playerSlot > GameSlot::LastPlayer) {
        CDSRect area(0, 0, 0, 0);
        for (int i = 0; i < GameDirection::Count; ++i)
            zones[i] = arena->AddTraceArea(i, &area, 0, this);
    }
    holdsSpecialPickup = false;
    deathSound = NULL;
    hitQuip = NULL;
    delayedQuip = NULL;
    trackedZone = NULL;
    changingWeaponFacing = false;
    reservedByte = 0;
    teleporting = false;
    game = session;
    bounds.SetOrigin(0, 0);
    bodyOffset.Set(0, 0);
    pendingMovement.Set(0, 0);
    opacity = FullOpacityPercent;

    const uint* tracks = playerTracks;
    if (vampire)
        tracks = vampireTracks;
    CDSReference<CDSFlxFile> track;
    previousWeaponImage = NULL;
    death = NULL;
    risingGhost = NULL;
    previousWeaponAnchor.Set(0, 0);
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
                ? static_cast<uchar>(DSRandom::Below(CGame::PlayerColorCount))
                : game->GetPlayerColor(playerSlot);
    if (vampire)
        color = CGame::VampireColor;
    else if (opponent && teamColor >= 0 && teamColor < CGame::PlayerColorCount)
        color = static_cast<uchar>(teamColor);

    IDSStorage* resources = dsApp->resources;
    for (int i = 0; i < GameDirection::Count; ++i) {
        track = resources->GetResourceAs<CDSFlxFile>(tracks[i]);
        track->CloseStream();
        player.AddTrackSource(track);
        track.Clear();
        scoreBySlot[i] = 0;
    }

    gaming = arena;
    weapon = new CWeapon(this, static_cast<CWeapon::Kind>(weaponKind), static_cast<uchar>(direction));
    gaming = NULL;
    player.SetCurrentTrack(direction, false);
    const double baseFrameDelayMs = 47.25;
    if (speedPercent != NormalSpeedPercent)
        player.SetFrameDelayMs(static_cast<uint>(ScaledDelayMs(baseFrameDelayMs)));
    IDSImage* frame = player.GetFrame();
    collision =
        ViewRect(CollisionInset, CollisionTop, frame->dimensions.x - CollisionInset, frame->dimensions.y);
    active = true;
    SetDepthOffset(0);
    frame->AddRef();
    image = frame;
    image->Subscribe(this);
    CGame::BuildPlayerPalette(image->GetPaletteEntries(), color);
    player.ResetTrack();
    EnableEvents(CDSEventRecord::Notify);

    const uint flags = EventSlot::PausedPeriodic;
    RegisterEventSlot(
        ReloadTimer, game->PlayerCount() == 1 ? SoloReloadStepMs : MultiplayerReloadStepMs, flags);
    if (vampire) {
        RegisterEventSlot(WanderTimer, 0, flags);
        RegisterEventSlot(AimTimer, 0, flags);
        RegisterEventSlot(FadeTimer, FadeStepMs, flags);
    } else if (opponent) {
        RegisterEventSlot(WanderTimer, 0, flags);
        RegisterEventSlot(AimTimer, 0, flags);
    } else if (playerSlot > GameSlot::LastPlayer) {
        RegisterEventSlot(TeleportTimer, 0, flags);
    }
}

void CBulanek::ApplyPickup(uchar kind, uchar itemSlot) {
    if (itemSlot != GameSlot::None) {
        CGameView* item = gaming->FindEntity(itemSlot);
        if (item) {
            if (kind == CWeapon::FromPickup)
                kind = item->GetPickupKind();
            gaming->DestroyEntity(item);
        }
    }
    if (IsLocalPlayer()) {
        if (kind == CWeapon::Shotgun)
            game->SendSpecialPickup(slot);
        else
            game->SendPickup(slot, kind, itemSlot);
    }
    if (kind == CWeapon::Mine) {
        uchar limit = game->GetMaxAmmoForKind(CWeapon::Mine);
        uchar count = ammo[CWeapon::Mine] + 1;
        ammo[CWeapon::Mine] = count > limit ? limit : count;
    } else {
        ammo[kind] = game->GetMaxAmmoForKind(kind);
    }
    if (IsLocalPlayer())
        EquipWeapon(static_cast<CWeapon::Kind>(kind));
    if (kind == CWeapon::Shotgun && gaming->weaponCount == CGaming::BasicWeaponCount)
        holdsSpecialPickup = true;
    PlayPickupSound(static_cast<CWeapon::Kind>(kind), &bounds);
}

void CGameView::InitEntity() {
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
    return &classInfo;
}

void* __cdecl CBitmap::CreateObject() {
    return new CBitmap;
}

void CBitmap::Render() {
    DrawImage();
}

CBitmap::CBitmap(int x, int y, CDSImage::Raster* source) : IDSBitmap(source) {
    bounds.SetOrigin(x, y);
    SetOwner(this);
}

void CBitmap::OnFrameMarker(CDSImage::Raster*, ushort marker) {
    CGaming* arena = gaming;
    if (slot == GameSlot::None || !arena || arena->MissingFlags(Modal))
        return;
    arena->OnScriptImageNotify(this, marker);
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

CShot::CShot(const POINT& origin, CGaming* world, uchar direction, uchar owner, Type kind,
             const CDSCollection* frames) {
    enum { FlightStepMs = 50, ShotDepth = 15, MaxSpread = 4 };
    spread = 0;
    facing = direction;
    shotType = kind;
    shooter = owner;
    sprite = world->LookupBulletFrameStrip(
        direction, frames, kind > FirstBurstShot ? FirstBurstShot : static_cast<int>(kind));
    bounds.SetOrigin(origin);
    bounds.SetSize(sprite->dimensions);
    expired = false;
    activePellets = (1 << PelletCount) - 1;
    SetDepthOffset(ShotDepth);
    RegisterEventSlot(FlightTimer, FlightStepMs, EventSlot::Periodic);
    CDSRect overlap(0, 0, 0, 0);
    CGameView* target = world->SpatialQuery(bounds, bounds, &overlap, true, true);
    if (target) {
        ResolveHit(target, world);
        expired = true;
        Hide();
        SuspendSlot(FlightTimer);
    }
    if (shotType >= FirstBurstShot)
        spread = DSRandom::Between(-MaxSpread, MaxSpread);
}

void CWeapon::OnFrameMarker(CDSImage::Raster*, ushort marker) {
    enum { LastBurstMarker = 3, TeleportChance = 40 };
    bool teleported = false;
    POINT muzzle;
    if (kind == Mine && marker == FirstMarker) {
        gaming->AddEntity(new CMina(owner), GameLayer::ByDepth);
        owner->DecrementWeaponAmmo();
        if (owner->GetSlot() > GameSlot::LastPlayer) {
            owner->Teleport();
            teleported = true;
        }
    }
    if (kind == MachineGun && marker < EndOfTrack) {
        uchar direction = owner->GetFacing();
        SetMuzzlePosition(muzzle, owner, machineGunMuzzleOffsets, direction);
        gaming->AddEntity(
            new CShot(muzzle, gaming, direction, owner->GetSlot(),
                      static_cast<CShot::Type>(marker + CShot::FirstBurstShot), NULL),
            GameLayer::ByDepth);
        PlaySound(marker < LastBurstMarker ? MachineGunFire : MachineGunEnd);
    }
    if (kind == RocketLauncher && marker == FirstMarker) {
        owner->DecrementWeaponAmmo();
        uchar direction = owner->GetFacing();
        SetMuzzlePosition(muzzle, owner, rocketMuzzleOffsets, direction);
        gaming->AddEntity(
            new CShot(muzzle, gaming, direction, owner->GetSlot(), CShot::Rocket, NULL), GameLayer::ByDepth);
        PlaySound(RocketFire);
    } else if (marker == EndOfTrack) {
        if (kind > Pistol && !owner->GetAmmoForKind(kind) && !gaming->MissingFlags(CDSView::Modal)) {
            if (owner->IsLocalPlayer())
                owner->PostEvent(CDSEventRecord::Notify, GameEvent::SyncWeapon, kind, 0);
            if (owner->HoldsSpecialPickup()) {
                gaming->SpawnSpecialPickupIfAllowed(false);
                owner->DropSpecialPickup();
            }
        }
        if (owner->GetSlot() > GameSlot::LastPlayer && !teleported) {
            CBulanek* bot = owner;
            const bool special = bot->IsVampireSlot() || bot->IsScriptOpponentSlot();
            if (special)
                bot->TryBotRandomAction();
            else if (CGaming::RandomRange(0, 99) < TeleportChance)
                owner->Teleport();
        }
    }
}

ClassRegEntry CBitmap::classInfo(ClassId, &CGameView::classInfo, CreateObject);

CDSInterfaceLink CBitmap::bitmapLink(&classInfo, &IDSBitmap::interfaceInfo,
    CastClassInterface<CBitmap, IDSBitmap>);
