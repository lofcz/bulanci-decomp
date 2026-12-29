#include "CBulanek.h"
#include "CGame.h"
#include "CDSApp.h"
#include "CDeath.h"
#include "CDeath2.h"
#include "CGaming.h"
#include "CPanel.h"
#include "CDSClassRegistry.h"
#include "GameSound.h"
#include "GameSample.h"
#include <limits.h>
#include "DSRandom.h"

static uint hitQuipSamples[GameSlot::PlayerCount] = {
    GameSample::Player1Hit, GameSample::Player2Hit, GameSample::Player3Hit, GameSample::Player4Hit
};
static uint spawnQuipSamples[GameSlot::PlayerCount] = {
    GameSample::Player1Spawn, GameSample::Player2Spawn, GameSample::Player3Spawn, GameSample::Player4Spawn
};
static uint delayedQuipSamples[GameSlot::PlayerCount] = {
    GameSample::Player1Delayed, GameSample::Player2Delayed, GameSample::Player3Delayed, GameSample::Player4Delayed
};

static inline void TranslateRect(RECT* rect, int x, int y) {
    rect->left += x;
    rect->top += y;
    rect->right += x;
    rect->bottom += y;
}

static inline void TranslateRect(RECT* rect, const CDSImage::Point& offset) {
    rect->left += offset.x;
    rect->top += offset.y;
    rect->right += offset.x;
    rect->bottom += offset.y;
}

static inline CDSRect MakeZoneBounds(int left, int top, int right, int bottom) {
    CDSRect area;
    area.bottom = bottom;
    area.right = right;
    area.SetOrigin(left, top);
    return area;
}

ClassRegEntry CBulanek::classInfo(ClassId, &CGameView::classInfo, CreateObject);

CDSInterfaceLink CBulanek::updatedLink(&classInfo, &IDSUpdated::interfaceInfo,
    CastClassInterface<CBulanek, IDSUpdated>);

void CBulanek::SyncWeaponFrame() {
    if (!weapon)
        return;
    if (previousWeaponAnchor.x == weapon->frameAnchor.x && previousWeaponAnchor.y == weapon->frameAnchor.y &&
        previousWeaponImage == weapon->currentImage) {
        Invalidate(NULL, false);
        return;
    }
    previousWeaponAnchor = weapon->frameAnchor;
    previousWeaponImage = weapon->currentImage;
    if (!updatingWeapon)
        StepMovementAndCollision();
}

void CBulanek::FinishTeleport() {
    if (teleporting) {
        if (gaming)
            gaming->PostEvent(
                CDSEventRecord::Notify, GameEvent::RemoveTeleportPoints, CDSEventRecord::SenderData(this), 0);
        teleporting = false;
    }
}

void CBulanek::CollectBonus(GameBonus::Kind kind) {
    game->StartBonus(kind, slot, false);
}

CWeapon::Kind CBulanek::GetActiveWeaponKind() const {
    return weapon->GetKind();
}

bool CBulanek::HasReachedDeathLimit() const {
    return game->HasReachedDeathLimit(GetSlot());
}

uint CBulanek::GetSpawnQuipSlot() const {
    if (IsVampireSlot())
        return GameSample::VampireSpawn;
    return spawnQuipSamples[quipIndex];
}

uint CBulanek::GetDelayedQuipSlot() const {
    if (IsVampireSlot())
        return GameSample::VampireDelayed;
    return delayedQuipSamples[quipIndex];
}

uint CBulanek::GetHitQuipSlot() const {
    if (IsVampireSlot())
        return GameSample::VampireHit;
    return hitQuipSamples[quipIndex];
}

void CBulanek::GetAnimationAnchor(CDSImage::Point* result) const {
    result->x = bodyOffset.x + frameAnchor.x + bounds.left;
    result->y = bodyOffset.y + frameAnchor.y + bounds.top;
}

void CBulanek::RefreshHudWeaponStrip() {
    if (gaming)
        gaming->scorePanel->UpdatePlayerAmmoStrip(this);
}

bool CBulanek::IsLocalPlayer() const {
    if (slot < GameSlot::PlayerCount)
        return game->IsLocalPlayerSlot(GetSlot());
    return game->IsHost();
}

static inline uint RandomDelayMs(int minSeconds, int maxSeconds) {
    return DSRandom::Between(minSeconds, maxSeconds) * 1000;
}

static inline void RestartTimer(IDSUpdated* scheduler, CBulanek::Timer timer, uint delayMs) {
    scheduler->SetEventDelayMs(timer, delayMs);
    scheduler->SetEventLastFireMs(timer, IDSUpdated::EventSlot::Now);
    if (scheduler->GetEventSlot(timer)->IsSuspended())
        scheduler->ResumeSlot(timer, IDSUpdated::EventSlot::Now);
}

void CBulanek::ArmTeleportTimer() {
    if (IsBotSlot())
        RestartTimer(this, TeleportTimer, RandomDelayMs(5, 15));
}

void CBulanek::ArmSpecialSlotTimers() {
    if (IsVampireSlot() || IsScriptOpponentSlot()) {
        RestartTimer(this, WanderTimer, RandomDelayMs(1, 10));
        RestartTimer(this, AimTimer, AimIntervalMs);
    }
}

void CBulanek::OnShow(bool shown) {
    CDSView::OnShow(shown);
    if (shown) {
        if (slot < GameSlot::PlayerCount)
            color = game->GetPlayerColor(GetSlot());
        CGame::BuildPlayerPalette(image->GetPaletteEntries(), color);
        ArmTeleportTimer();
        ArmSpecialSlotTimers();
    }
}

uchar CBulanek::GetCurrentWeaponAmmo() const {
    return GetAmmoForKind(weapon->kind);
}

void CBulanek::CopyCollisionRectLocal(RECT* rect) const {
    collision.CopyTo(*rect);
    TranslateRect(rect, bodyOffset);
}

RECT* CBulanek::OffsetCollisionRectByFacing(const RECT* origin, RECT* rect, int direction) const {
    if (direction >= GameDirection::Up)
        TranslateRect(rect, facingAxis, origin->top);
    else
        TranslateRect(rect, origin->left, facingAxis);
    return rect;
}

bool CBulanek::CanDispatchPlayerAction(int action, bool pressed) const {
    if (!IsVisible())
        return false;
    if (action == GameAction::NextWeapon || action == GameAction::Fire)
        return pressed && weapon && weapon->IsIdle();
    return pressed || (action >= 0 && action == GetFacing());
}

void CBulanek::DecrementWeaponAmmo() {
    if (unlimitedAmmo || slot >= GameSlot::PlayerCount)
        return;
    CWeapon::Kind kind = weapon->GetKind();
    if (kind != CWeapon::Pistol || GetCurrentWeaponAmmo()) {
        if (--ammo[kind] == 0 && kind == CWeapon::Pistol) {
            reloadProgress = 0;
            ResumeSlot(ReloadTimer, EventSlot::Now);
        }
        RefreshHudWeaponStrip();
    }
}

void CBulanek::ReloadPistol() {
    if (!GetEventSlot(ReloadTimer)->IsSuspended())
        SuspendSlot(ReloadTimer);
    ammo[CWeapon::Pistol] = game->GetMaxAmmoForKind(CWeapon::Pistol);
    CDSAudioPlayer::PlayAndRelease(CDSAudioBank::TriggerBankSample(
        CDSAudioPlayer::EffectsChannel, NULL, GameSample::Reload, GameSound::GetPan(&bounds)));
    if (weapon->GetKind() == CWeapon::Pistol)
        RefreshHudWeaponStrip();
}

bool CBulanek::AdaptDisplayRect(CDSRect* rect) {
    if (player.IsSuspended()) {
        if (GetFacing() >= GameDirection::Up)
            facingAxis = rect->left;
        else
            facingAxis = rect->top;
    }
    return CDSView::AdaptDisplayRect(rect);
}

void CBulanek::Render() {
    enum { InvisibleOpacity = 0x303030, LeftWeaponSplit = -7, RightWeaponSplit = 5 };
    IDSImage::BlitOptions options;
    options.flags = 0;
    if (invisible) {
        if (!IsLocalPlayer() || (game->PlayerCount() == 1 && slot))
            return;
        options.opacity = InvisibleOpacity;
        options.flags |= IDSImage::BlitOptions::OverrideOpacity;
    }
    if (!invisible && opacity != FullOpacityPercent) {
        options.opacity =
            (opacity * UCHAR_MAX / FullOpacityPercent) * (CDSRasterBlit::FullOpacity / UCHAR_MAX);
        options.flags |= IDSImage::BlitOptions::OverrideOpacity;
    }

    ViewRect body(0, 0, 0, 0), destination(0, 0, 0, 0), source(0, 0, 0, 0);
    const CDSImage::Point& size = weapon->currentImage->dimensions;
    destination.topLeft.Set(screenBounds.left + weaponOffset.x, screenBounds.top + weaponOffset.y);
    IDSImage* canvas = dsApp->GetBackBuffer();
    switch (GetFacing()) {
    case GameDirection::Left:
    case GameDirection::Right:
        if (GetFacing() == GameDirection::Left)
            destination.SetSize(size.x, size.y / 2 + LeftWeaponSplit);
        else
            destination.SetSize(size.x, size.y / 2 + RightWeaponSplit);
        source.topLeft.Set(0, 0);
        source.bottomRight.y = destination.bottomRight.y - destination.topLeft.y;
        source.bottomRight.x = destination.bottomRight.x - destination.topLeft.x;
        canvas->BlitDispatch(destination.AsRect(), weapon->currentImage, source.AsRect(), &options);
        break;
    case GameDirection::Up:
        destination.SetSize(size.x, size.y);
        canvas->BlitDispatch(destination.AsRect(), weapon->currentImage, NULL, &options);
        break;
    }

    body.topLeft.Set(screenBounds.left + bodyOffset.x, screenBounds.top + bodyOffset.y);
    body.SetSize(image->dimensions.x, image->dimensions.y);
    canvas->BlitDispatch(body.AsRect(), image, NULL, &options);

    switch (GetFacing()) {
    case GameDirection::Left:
    case GameDirection::Right:
        destination.topLeft.y += source.bottomRight.y;
        destination.SetSize(size.x, size.y - source.bottomRight.y);
        source.topLeft.y = source.bottomRight.y;
        source.bottomRight.y = size.y;
        canvas->BlitDispatch(destination.AsRect(), weapon->currentImage, source.AsRect(), &options);
        break;
    case GameDirection::Down:
        destination.SetSize(size.x, size.y);
        canvas->BlitDispatch(destination.AsRect(), weapon->currentImage, NULL, &options);
        break;
    }
}

void CBulanek::OnMove(CDSImage::Raster*, const CDSImage::Point* delta) {
    movement = *delta;
}

void CBulanek::OnRegions(CDSImage::Raster*, int, const CDSImage::Region* regions) {
    frameAnchor = regions->position;
}

void CBulanek::SnapPositionToFacingAxis() {
    player.Pause();
    if (GetFacing() >= GameDirection::Up)
        SetPosition(facingAxis, bounds.top);
    else
        SetPosition(bounds.left, facingAxis);
}

void CBulanek::PlayPickupSound(CWeapon::Kind kind, const RECT* bounds) {
    static const CWeapon::Sound sounds[CWeapon::KindCount] = {
        CWeapon::Silent, CWeapon::ShotgunPickup, CWeapon::MinePickup,
        CWeapon::Silent, CWeapon::MachineGunPickup, CWeapon::RocketPickup
    };
    GameSound::PlayWeaponSound(sounds[kind], kind, bounds);
}

ClassRegEntry* CBulanek::GetObjectClassTable() {
    return &classInfo;
}

bool CBulanek::CheckSlotCollision(uchar targetSlot, int direction) {
    if (!game->IsHost())
        return false;
    CGameView* target = gaming->FindEntity(targetSlot);
    if (!target)
        return false;
    CDSRect gap(0, 0, 0, 0), actor(0, 0, 0, 0);
    target->GetWorldCollisionRect(&gap);
    GetWorldCollisionRect(&actor);
    switch (direction) {
    case GameDirection::Up:
        gap.top = gap.bottom;
        gap.bottom = actor.top;
        break;
    case GameDirection::Down:
        gap.bottom = gap.top;
        gap.top = actor.bottom;
        break;
    case GameDirection::Left:
        gap.left = gap.right;
        gap.right = actor.left;
        break;
    case GameDirection::Right:
        gap.right = gap.left;
        gap.left = actor.right;
        break;
    }
    switch (direction) {
    case GameDirection::Up:
    case GameDirection::Down:
        gap.left = gap.left > actor.left ? gap.left : actor.left;
        gap.right = gap.right > actor.right ? actor.right : gap.right;
        break;
    case GameDirection::Left:
    case GameDirection::Right:
        gap.top = gap.top > actor.top ? gap.top : actor.top;
        gap.bottom = gap.bottom > actor.bottom ? actor.bottom : gap.bottom;
        break;
    }
    const CDSRect initial = gap;
    CGameView* hits[64];
    CGaming* arena = gaming;
    int count = arena->CollectEntitiesInRect(&gap, hits, true);
    for (int i = 0; i < count; ++i) {
        CDSRect hit(0, 0, 0, 0);
        hits[i]->GetWorldCollisionRect(&hit);
        gap.Union(hit);
    }
    switch (direction) {
    case GameDirection::Up:
    case GameDirection::Down:
        if (initial.left != gap.left && initial.right != gap.right)
            return false;
    case GameDirection::Left:
    case GameDirection::Right:
        if (initial.top != gap.top && initial.bottom != gap.bottom)
            return false;
    }
    return true;
}

bool CBulanek::CheckSlotMaskCollisions(uint mask, int direction) {
    if (!game->IsHost())
        return false;
    for (uchar index = 0; mask; ++index) {
        uint bit = 1u << index;
        if (mask & bit) {
            if (CheckSlotCollision(index, direction))
                return true;
            mask &= ~bit;
        }
    }
    return false;
}

int CBulanek::GetDrawDepth() const {
    RECT rect = collision;
    TranslateRect(&rect, bodyOffset);
    OffsetCollisionRectByFacing(&bounds, &rect, GetFacing());
    return rect.bottom;
}

RECT* CBulanek::GetWorldCollisionRect(RECT* rect) const {
    CopyCollisionRectLocal(rect);
    return OffsetCollisionRectByFacing(&bounds, rect, player.currentTrack);
}

CGameView* CGaming::SpatialQuery(const CDSRect& proposed, const CDSRect& previous, CDSRect* overlap,
                                 bool includePrevious, bool ignoreFireThrough) {
    CGameView* view = static_cast<CGameView*>(entityRoot->GetFirstChild());
    while (view) {
        if (view->active) {
            view->GetWorldCollisionRect(overlap);
            CDSRect clipped = proposed;
            if (!clipped.Intersect(*overlap).IsEmpty() && (includePrevious || !previous.Overlaps(*overlap)) &&
                (!ignoreFireThrough || !view->fireThrough))
                return view;
        }
        view = static_cast<CGameView*>(view->GetNextSibling());
    }
    return NULL;
}

void CBulanek::ClampMoveRectByCollision(
    const CDSRect&, CDSRect& proposed, CDSRect& hitbox, const CDSRect& previousHitbox) {
    if (!gaming || hitbox == previousHitbox)
        return;
    CDSRect overlap(0, 0, 0, 0);
    bool blocked = false;
    CDSImage::Point before(hitbox.left, hitbox.top);
    CGameView* obstacle = gaming->SpatialQuery(hitbox, previousHitbox, &overlap, false, false);
    int height = parent->Height();
    int width = parent->Width();
    switch (GetFacing()) {
    case GameDirection::Up: {
        int top = hitbox.top;
        if (top < 0) {
            top = 0;
            blocked = true;
        }
        if (obstacle && hitbox.top < previousHitbox.top) {
            top = overlap.bottom;
            blocked = true;
        }
        if (top != hitbox.top) {
            hitbox.bottom += top - hitbox.top;
            hitbox.top = top;
        }
        break;
    }
    case GameDirection::Left: {
        int left = hitbox.left;
        if (left < 0) {
            left = 0;
            blocked = true;
        }
        if (obstacle && hitbox.left < previousHitbox.left) {
            left = overlap.right;
            blocked = true;
        }
        if (left != hitbox.left) {
            hitbox.right += left - hitbox.left;
            hitbox.left = left;
        }
        break;
    }
    case GameDirection::Down: {
        int bottom = hitbox.bottom;
        if (bottom > height) {
            bottom = height;
            blocked = true;
        }
        if (obstacle && hitbox.top > previousHitbox.top) {
            bottom = overlap.top;
            blocked = true;
        }
        if (bottom != hitbox.bottom) {
            hitbox.top += bottom - hitbox.bottom;
            hitbox.bottom = bottom;
        }
        break;
    }
    case GameDirection::Right: {
        int right = hitbox.right;
        if (right > width) {
            right = width;
            blocked = true;
        }
        if (obstacle && hitbox.left > previousHitbox.left) {
            right = overlap.left;
            blocked = true;
        }
        if (right != hitbox.right) {
            hitbox.left += right - hitbox.right;
            hitbox.right = right;
        }
        break;
    }
    }
    proposed.Offset(hitbox.left - before.x, hitbox.top - before.y);
    if ((IsVampireSlot() || IsScriptOpponentSlot()) && blocked)
        PostEvent(CDSEventRecord::Notify, GameEvent::BotBlocked, 0, 0);
}

bool CBulanek::SetFacingTrack(int direction, bool play) {
    if (teleporting)
        return false;
    if (!player.IsSuspended()) {
        SnapPositionToFacingAxis();
        player.ResetTrack();
    }
    if (GetFacing() != direction) {
        updatingWeapon = true;
        weapon->SetFacing(direction);
        updatingWeapon = false;
        player.SetCurrentTrack(direction, true);
        FreeSlotIfLive(FireTimer);
    }
    if (!play) {
        if (IsLocalPlayer())
            game->SendPlayerState(slot, direction | PlayerState::Face, &bounds);
    } else {
        player.Play(true);
    }
    return true;
}

void* __cdecl CBulanek::CreateObject() {
    return new CBulanek;
}

void CBulanek::QueuePlayback(CDynPtrArray* entries) {
    if (!player.IsSuspended())
        PauseEntry::Append(entries, &player);
    for (int i = 0; i < TimerCount; ++i) {
        if (GetEventSlot(i) && !GetEventSlot(i)->IsSuspended())
            PauseEntry::Append(entries, GetEventSlot(i));
    }
    CWeapon* current = weapon;
    if (!current->IsIdle())
        PauseEntry::Append(entries, &weapon->player);
}

bool CBulanek::StepMovementAndCollision() {
    const CDSImage::Point& weaponSize = weapon->currentImage->dimensions;
    const CDSImage::Point& bodySize = image->dimensions;
    CDSRect frameBounds(0, 0, weaponSize.x, weaponSize.y);
    CDSRect bodyRect(0, 0, bodySize.x, bodySize.y);
    CDSRect composite(0, 0, 0, 0);
    CDSRect previousCollision(0, 0, 0, 0);
    bodyRect.Offset(weapon->frameAnchor.x - frameAnchor.x, weapon->frameAnchor.y - frameAnchor.y);
    composite = frameBounds;
    composite.Union(bodyRect);

    CDSImage::Point nextBodyOffset(bodyRect.left - composite.left, bodyRect.top - composite.top);
    weaponOffset.Set(-composite.left, -composite.top);
    CDSImage::Point position;
    position.y = bounds.top + bodyOffset.y + movement.y - nextBodyOffset.y;
    position.x = bounds.left + bodyOffset.x + movement.x - nextBodyOffset.x;
    const int bottom = composite.bottom - composite.top + position.y;
    const int right = composite.right - composite.left + position.x;
    composite.BottomRight().Set(right, bottom);
    composite.SetOrigin(position);

    CopyCollisionRectLocal(&previousCollision);
    bodyOffset = nextBodyOffset;
    movement.Set(0, 0);
    CopyCollisionRectLocal(&frameBounds);
    OffsetCollisionRectByFacing(&bounds, &previousCollision, previousFacing);
    previousFacing = GetFacing();
    if (player.IsSuspended()) {
        if (previousFacing >= GameDirection::Up)
            facingAxis = composite.left;
        else
            facingAxis = composite.top;
    }
    OffsetCollisionRectByFacing(&composite, &frameBounds, previousFacing);
    ClampMoveRectByCollision(bounds, composite, frameBounds, previousCollision);
    if (!AdaptDisplayRect(&composite))
        Invalidate(NULL, false);
    return true;
}

void CBulanek::OnDirty(CDSImage::Raster*, const RECT*, uint) {
    StepMovementAndCollision();
}

bool CBulanek::TeleportTo(int x, int y, bool force) {
    if (death || teleporting || !gaming || gaming->MissingFlags(Modal) || !IsVisible())
        return false;
    bool started = gaming->CreateTeleportPair(this, x, y, force);
    if (started) {
        CDSAudioPlayer::PlayAndRelease(CDSAudioBank::TriggerBankSample(
            CDSAudioPlayer::EffectsChannel, NULL, GameSample::Teleport, GameSound::GetPan(&bounds)));
        if (IsSpecialSlot())
            SetFacingTrack(GetFacing(), false);
        teleporting = true;
        ArmTeleportTimer();
    }
    return started;
}

void CBulanek::EquipWeapon(CWeapon::Kind kind) {
    if (IsVampireSlot() || IsScriptOpponentSlot())
        return;
    if (weapon) {
        weapon->ReleaseObject();
        weapon = NULL;
    }
    weapon = new CWeapon(this, kind, static_cast<uchar>(GetFacing()));
    StepMovementAndCollision();
    if (IsLocalPlayer())
        game->SendWeaponSelection(slot, kind);
    if (slot > GameSlot::LastPlayer) {
        for (uchar i = 0; i < CWeapon::KindCount; ++i)
            ammo[i] = game->GetMaxAmmoForKind(i);
    }
    RefreshHudWeaponStrip();
}

void CBulanek::CycleWeaponPickup() {
    CWeapon::Kind current = weapon->GetKind();
    uchar next = current + 1;
    while (current != next) {
        if (next == gaming->weaponCount)
            next = CWeapon::Pistol;
        if (ammo[next] || next == CWeapon::Pistol)
            break;
        ++next;
    }
    if (current != next)
        EquipWeapon(static_cast<CWeapon::Kind>(next));
}

void CBulanek::SyncWeaponFromSpawner() {
    uchar kind = static_cast<uchar>(gaming->weaponCount);
    while (kind--) {
        if (ammo[kind] || kind == CWeapon::Pistol)
            break;
    }
    if (kind != weapon->GetKind())
        EquipWeapon(static_cast<CWeapon::Kind>(kind));
}

void CBulanek::Respawn(bool remote, uchar direction, const CDSImage::Point* position) {
    gaming->ClearEntity(death);
    gaming->ClearEntity(risingGhost);
    Show();
    active = true;
    if (remote) {
        SetPosition(position->x, position->y);
        SetFacingTrack(direction, false);
    } else {
        enum { ShotgunThreshold = 10 };
        if (slot > GameSlot::LastPlayer)
            EquipWeapon(DSRandom::Between(0, 100) < ShotgunThreshold ? CWeapon::Shotgun : CWeapon::Pistol);
        gaming->PlaceAtSafeLocation(this);
        CDSImage::Point spawn(bounds.left, bounds.top);
        SetFacingTrack(direction, false);
        game->SendRespawn(slot, direction, &spawn);
        ArmTeleportTimer();
    }
    CDSAudioPlayer::PlayAndRelease(CDSAudioBank::TriggerBankSample(
        CDSAudioPlayer::EffectsChannel, NULL, GetSpawnQuipSlot(), GameSound::GetPan(&bounds)));
    if (IsVampireSlot()) {
        opacity = 0;
        if (GetEventSlot(FadeTimer)->IsSuspended())
            ResumeSlot(FadeTimer, EventSlot::Now);
        Invalidate(NULL, false);
    }
}

void CBulanek::OnDeath(uchar attacker, uchar flags) {
    hitsRemaining = maxHits;
    if (IsVampireSlot())
        flags |= CDeath::Blast;
    opacity = FullOpacityPercent;
    if (IsVampireSlot() && GetEventSlot(FadeTimer) && !GetEventSlot(FadeTimer)->IsSuspended())
        SuspendSlot(FadeTimer);
    Hide();
    CGaming* arena = gaming;
    active = false;
    lastAttacker = attacker;
    int sample = GameSample::Death;
    if (arena->GetWeaponKindAtSlot(attacker) == CWeapon::Shotgun)
        sample = GameSample::ShotgunDeath;
    ++deathCount;
    ReleaseAudioPlayerRef(hitQuip);
    if (flags & CDeath::Blast) {
        arena->SendScriptEvent(lastAttacker, GameEvent::HitQuip, 0, 0);
        lastAttacker = GameSlot::None;
    } else {
        deathSound = CDSAudioBank::TriggerBankSample(
            CDSAudioPlayer::EffectsChannel, NULL, sample, GameSound::GetPan(&bounds), this);
        CDSAudioPlayer::PlayAndRelease(deathSound);
    }
    death = new CDeath(this, GetGaming(), flags);
    death->BindAnimation();
    arena->AddEntity(death, GameLayer::ByDepth);
    if (IsVampireSlot()) {
        risingGhost = new CDeath2(this, GetGaming());
        risingGhost->BindAnimation();
        arena->AddEntity(risingGhost, GameLayer::ByDepth);
    }
    FinishTeleport();
    if (IsBotSlot() && !GetEventSlot(TeleportTimer)->IsSuspended())
        SuspendSlot(TeleportTimer);
    if (!HasAimZones() && IsLocalPlayer() && weapon->GetKind() != CWeapon::Pistol)
        EquipWeapon(CWeapon::Pistol);
    if (holdsSpecialPickup)
        arena->SpawnSpecialPickupIfAllowed(false);
    holdsSpecialPickup = false;
    for (uchar i = CWeapon::KindCount - 1; i; --i)
        ammo[i] = 0;
    gaming->UpdateRoundState(this);
}

void CBulanek::SetBounds(CDSRect* rect) {
    CDSView::SetBounds(rect);
    if (gaming)
        gaming->TickPlayerCollisions(this);
    if (HasAimZones()) {
        CDSRect area(0, 0, 0, 0);
        GetWorldCollisionRect(&area);
        zones[GameDirection::Up]->bounds = MakeZoneBounds(area.left, 0, area.right, area.top);
        zones[GameDirection::Down]->bounds =
            MakeZoneBounds(area.left, area.bottom, area.right, GameArea::Bottom);
        zones[GameDirection::Left]->bounds = MakeZoneBounds(0, area.top, area.left, area.bottom);
        zones[GameDirection::Right]->bounds =
            MakeZoneBounds(area.right, area.top, GameArea::Right, area.bottom);
        if (gaming) {
            for (int i = 0; i < GameDirection::Count; ++i)
                gaming->RefreshTraceArea(zones[i]);
        }
    }
}

void CBulanek::UpdateFacingAxisAfterTeleport() {
    if (GetFacing() >= GameDirection::Up) {
        facingAxis = bounds.left;
        return;
    }
    if (facingAxis != bounds.top) {
        facingAxis = bounds.top;
        gaming->TickPlayerCollisions(this);
    }
}

void CBulanek::TriggerPrimaryActionAndBroadcast() {
    if (!IsVisible())
        return;
    CWeapon* current = weapon;
    if (current->IsIdle()) {
        weapon->DispatchAction();
        if (IsLocalPlayer())
            game->SendPlayerFire(slot);
    }
}

void CBulanek::ApplyAction(int action, bool pressed) {
    if (pressed) {
        if (action == GameAction::NextWeapon)
            CycleWeaponPickup();
        else if (action == GameAction::Fire)
            TriggerPrimaryActionAndBroadcast();
        else {
            if (IsLocalPlayer())
                game->SendPlayerState(slot, action, &bounds);
            SetFacingTrack(action, true);
        }
    } else {
        SnapPositionToFacingAxis();
        player.ResetTrack();
        if (IsLocalPlayer())
            game->SendPlayerState(slot, action + PlayerState::Stop, &bounds);
    }
}

void CBulanek::TryBotRandomAction() {
    enum { StopDenominator = 13 };
    if (!IsLocalPlayer())
        return;
    CWeapon* current = weapon;
    if (!current->IsIdle())
        return;
    if (DSRandom::Below(StopDenominator) == 0 && !player.IsSuspended()) {
        ApplyAction(GetFacing(), false);
        return;
    }
    int direction = DSRandom::Below(GameDirection::Count);
    if (CanDispatchPlayerAction(direction, true))
        ApplyAction(direction, true);
}

void CBulanek::OnTimer(uint index) {
    enum { FadeStep = 10 };
    switch (index) {
    case ReloadTimer:
        if (++reloadProgress == ReloadSteps) {
            SuspendSlot(ReloadTimer);
            if (IsLocalPlayer()) {
                ReloadPistol();
                game->SendReload(slot);
            }
        } else if (weapon->GetKind() == CWeapon::Pistol) {
            RefreshHudWeaponStrip();
        }
        break;
    case FireTimer:
        TriggerPrimaryActionAndBroadcast();
        break;
    case TeleportTimer: {
        CWeapon* current = weapon;
        if (current->IsIdle())
            Teleport();
        break;
    }
    case WanderTimer: {
        CWeapon* current = weapon;
        if (current->IsIdle() && IsSpecialSlot()) {
            TryBotRandomAction();
            ArmSpecialSlotTimers();
        }
        break;
    }
    case AimTimer:
        if (HasAimZones()) {
            for (int i = 0; i < GameDirection::Count; ++i) {
                if ((zones[i]->occupantMask & TraceArea::PlayerMask) &&
                    CheckSlotMaskCollisions(zones[i]->occupantMask & TraceArea::PlayerMask, zones[i]->id)) {
                    if (SetFacingTrack(zones[i]->id, false))
                        RegisterEventSlot(FireTimer, static_cast<uint>(ScaledDelayMs(ReactionDelayMs)),
                                          EventSlot::TrackTime);
                    break;
                }
            }
        }
        break;
    case FadeTimer:
        opacity += FadeStep;
        if (opacity > FullOpacityPercent) {
            opacity = FullOpacityPercent;
            SuspendSlot(FadeTimer);
        }
        Invalidate(NULL, false);
        break;
    }
}

void CBulanek::OnEvent(ushort message, uint first, uint second) {
    switch (message) {
    case GameEvent::Hit: {
        int& killCredit = GameEvent::HitCredit(second);
        if (IsVisible() && !invulnerable) {
            bool killed = !IsSpecialSlot() || --hitsRemaining == 0;
            if (killed)
                OnDeath(GameEvent::HitAttacker(first), GameEvent::HitFlags(first));
            else
                killCredit = 0;
        } else {
            killCredit = 0;
        }
        return;
    }
    case GameEvent::Kill: {
        uchar victim = static_cast<uchar>(first);
        if (gaming->IsPlayerSlotOccupied(victim)) {
            ++score;
            if (victim < GameSlot::PlayerCount)
                ++scoreBySlot[victim];
            gaming->UpdateScoreHud(this);
        }
        return;
    }
    case GameEvent::SyncWeapon:
        SyncWeaponFromSpawner();
        return;
    case GameEvent::SoundEnded: {
        CDSAudioPlayer* sound = CDSEventRecord::Sender<CDSAudioPlayer>(first);
        if (deathSound == sound) {
            deathSound = NULL;
            delayedQuip = CDSAudioBank::TriggerBankSample(
                CDSAudioPlayer::EffectsChannel, NULL, GetDelayedQuipSlot(), GameSound::GetPan(&bounds), this);
            CDSAudioPlayer::PlayAndRelease(delayedQuip);
        } else if (hitQuip == sound) {
            hitQuip = NULL;
        } else if (delayedQuip == sound) {
            delayedQuip = NULL;
            if (lastAttacker != GameSlot::None) {
                gaming->SendScriptEvent(lastAttacker, GameEvent::HitQuip, 0, 0);
                lastAttacker = GameSlot::None;
            }
        }
        return;
    }
    case GameEvent::HitQuip:
        if (IsVisible() && !hitQuip) {
            hitQuip = CDSAudioBank::TriggerBankSample(
                CDSAudioPlayer::EffectsChannel, NULL, GetHitQuipSlot(), GameSound::GetPan(&bounds), this);
            CDSAudioPlayer::PlayAndRelease(hitQuip);
        }
        return;
    case GameEvent::StartBonus:
        switch (GameEvent::BonusKind(first)) {
        case GameBonus::Invisibility:
            if (GameEvent::BonusPlayer(first) == slot) {
                invisible = true;
                gaming->RetestTraceAreasForEntity(this);
                Invalidate(NULL, false);
            }
            break;
        case GameBonus::Invulnerability:
            if (GameEvent::BonusPlayer(first) == slot)
                invulnerable = true;
            break;
        case GameBonus::UnlimitedAmmo:
            if (GameEvent::BonusPlayer(first) == slot)
                unlimitedAmmo = true;
            break;
        }
        return;
    case GameEvent::EndBonus:
        switch (GameEvent::BonusKind(first)) {
        case GameBonus::Invisibility:
            if (GameEvent::BonusPlayer(first) == slot) {
                invisible = false;
                gaming->RetestTraceAreasForEntity(this);
                Invalidate(NULL, false);
            }
            break;
        case GameBonus::Invulnerability:
            if (GameEvent::BonusPlayer(first) == slot)
                invulnerable = false;
            break;
        case GameBonus::UnlimitedAmmo:
            if (GameEvent::BonusPlayer(first) == slot)
                unlimitedAmmo = false;
            break;
        }
        return;
    case GameEvent::EnterZone: {
        enum { MaxReactionSteps = 3, ReactionStepMs = 500 };
        if (!HasAimZones())
            return;
        ushort flags = viewFlags;
        if ((flags & Visible) && !trackedZone && (flags & Attached)) {
            trackedZone = GameEvent::Zone(first);
            if (CheckSlotMaskCollisions(trackedZone->occupantMask & TraceArea::PlayerMask, trackedZone->id) &&
                SetFacingTrack(trackedZone->id, false)) {
                if (IsSpecialSlot())
                    RegisterEventSlot(
                        FireTimer, static_cast<uint>(ScaledDelayMs(ReactionDelayMs)), EventSlot::TrackTime);
                else
                    RegisterEventSlot(FireTimer, CGaming::RandomRange(0, MaxReactionSteps) * ReactionStepMs,
                                      EventSlot::TrackTime);
            }
        }
        return;
    }
    case GameEvent::LeaveZone:
        if (trackedZone) {
            FreeSlotIfLive(FireTimer);
            trackedZone = NULL;
        }
        return;
    case GameEvent::BotBlocked:
        TryBotRandomAction();
        return;
    default:
        CGameView::OnEvent(message, first, second);
    }
}

void CBulanek::ReleaseAudioPlayerRef(CDSAudioPlayer*& sound) {
    if (sound) {
        sound->ClearReceiver();
        sound->Stop(true);
        sound = NULL;
    }
}
