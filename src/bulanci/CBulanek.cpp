#include "CBulanek.h"

// !PROLOGUE BEGIN
#include "CGame.h"
#include "CDSApp.h"
#include "CDeath.h"
#include "CDeath2.h"
#include "CGaming.h"
#include "CPanel.h"
#include "CDSClassRegistry.h"
#include "CDSAudioBank.h"
#include "CDSAudioPlayer.h"
#include <stdlib.h>
#include "_Globals.h"

enum {
    ShotgunDeathSample = 22, DeathSample = 23,
    VampireSpawnSample = 38, VampireHitSample = 39, VampireDelayedSample = 40
};

uint hitQuipSamples[GameSlot::PlayerCount] = { 2, 5, 8, 11 };
uint spawnQuipSamples[GameSlot::PlayerCount] = { 1, 4, 7, 10 };
uint delayedQuipSamples[GameSlot::PlayerCount] = { 3, 6, 9, 12 };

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
// !PROLOGUE END

// !FUNC 0x0047bb10 BEGIN
ClassRegEntry bulanekClass(CBulanek::ClassId, &gameViewClass, CBulanek::CreateObject);
// !FUNC 0x0047bb10 END

// !FUNC 0x0047e1f0 BEGIN
// !FUNC 0x0047e1f0 END

// !FUNC 0x0047bb40 BEGIN
CDSInterfaceLink bulanekUpdated(&bulanekClass, &updatedInterface,
    CastClassInterface<CBulanek, IDSUpdated>);
// !FUNC 0x0047bb40 END

// !FUNC 0x004164b0 BEGIN
// !FUNC 0x004164b0 END

// !FUNC 0x0047e200 BEGIN
// !FUNC 0x0047e200 END

// !FUNC 0x0041bf00 BEGIN
void CBulanek::CBulanek_SyncWeaponWalkFromTrack() {
    if (!weapon)
        return;
    if (previousWeaponOrigin.x == weapon->origin.x && previousWeaponOrigin.y == weapon->origin.y &&
            previousWeaponImage == weapon->currentImage) {
        Invalidate(NULL, false);
        return;
    }
    previousWeaponOrigin = weapon->origin;
    previousWeaponImage = weapon->currentImage;
    if (!updatingWeapon)
        StepMovementAndCollision();
}
// !FUNC 0x0041bf00 END

// !FUNC 0x00416490 BEGIN
bool CBulanek::IsSpecialSlot() const {
    return IsVampireSlot() || IsScriptOpponentSlot();
}
// !FUNC 0x00416490 END

// !FUNC 0x004165d0 BEGIN
void CBulanek::FinishTeleport() {
    if (teleporting) {
        if (gaming)
            gaming->PostEvent(CDSEventRecord::Notify, GameEvent::RemoveTeleportPoints, reinterpret_cast<uint>(this), 0);
        teleporting = false;
    }
}
// !FUNC 0x004165d0 END

// !FUNC 0x00416610 BEGIN
void CBulanek::SendTeamScoreOnCollect(uint kind) {
    game->SendTeamScoreEvent(kind, slot, false);
}
// !FUNC 0x00416610 END

// !FUNC 0x00416630 BEGIN
uchar CBulanek::GetActiveWeaponKind() const {
    return weapon->kind;
}
// !FUNC 0x00416630 END

// !FUNC 0x00416650 BEGIN
bool CBulanek::HasReachedDeathLimit() const {
    return game->HasReachedDeathLimit(GetSlot());
}
// !FUNC 0x00416650 END

// !FUNC 0x00416670 BEGIN
uint CBulanek::GetSpawnQuipSlot() const {
    if (IsVampireSlot())
        return VampireSpawnSample;
    return spawnQuipSamples[quipIndex];
}
// !FUNC 0x00416670 END

// !FUNC 0x00416690 BEGIN
uint CBulanek::GetDelayedQuipSlot() const {
    if (IsVampireSlot())
        return VampireDelayedSample;
    return delayedQuipSamples[quipIndex];
}
// !FUNC 0x00416690 END

// !FUNC 0x004166b0 BEGIN
uint CBulanek::GetHitQuipSlot() const {
    if (IsVampireSlot())
        return VampireHitSample;
    return hitQuipSamples[quipIndex];
}
// !FUNC 0x004166b0 END

// !FUNC 0x004166d0 BEGIN
void CBulanek::GetAnimationAnchor(CDSImage::Point* result) const {
    result->x = collisionOffset.x + origin.x + bounds.left;
    result->y = collisionOffset.y + origin.y + bounds.top;
}
// !FUNC 0x004166d0 END

// !FUNC 0x00416700 BEGIN
void CBulanek::RefreshHudWeaponStrip() {
    if (gaming)
        gaming->scorePanel->UpdatePlayerAmmoStrip(this);
}
// !FUNC 0x00416700 END

// !FUNC 0x00416720 BEGIN
bool CBulanek::IsLocalPlayer() const {
    if (slot < GameSlot::PlayerCount)
        return game->IsLocalPlayerSlot(GetSlot());
    return game->FirstLocalPlayer() == 0;
}
// !FUNC 0x00416720 END

// !FUNC 0x00417260 BEGIN
void CBulanek::ArmTeleportTimer() {
    if (slot > GameSlot::LastPlayer && !IsVampireSlot() && !IsScriptOpponentSlot()) {
        Scheduler_SetEventDelayMs(TeleportTimer, (rand() * 11 / (RAND_MAX + 1) + 5) * 1000);
        Scheduler_SetEventLastFireMs(TeleportTimer, -1);
        if (Scheduler_GetEventSlot(TeleportTimer)->flags & EventSlot::Suspended)
            Scheduler_ResumeSlot(TeleportTimer, -1);
    }
}
// !FUNC 0x00417260 END

// !FUNC 0x004172d0 BEGIN
void CBulanek::ArmSpecialSlotTimers() {
    if (IsVampireSlot() || IsScriptOpponentSlot()) {
        Scheduler_SetEventDelayMs(WanderTimer, (rand() * 10 / (RAND_MAX + 1) + 1) * 1000);
        Scheduler_SetEventLastFireMs(WanderTimer, -1);
        if (Scheduler_GetEventSlot(WanderTimer)->flags & EventSlot::Suspended)
            Scheduler_ResumeSlot(WanderTimer, -1);
        Scheduler_SetEventDelayMs(AimTimer, 2000);
        Scheduler_SetEventLastFireMs(AimTimer, -1);
        if (Scheduler_GetEventSlot(AimTimer)->flags & EventSlot::Suspended)
            Scheduler_ResumeSlot(AimTimer, -1);
    }
}
// !FUNC 0x004172d0 END

// !FUNC 0x00417380 BEGIN
void CBulanek::OnShow(uchar shown) {
    CDSView::OnShow(shown);
    if (shown) {
        if (slot < GameSlot::PlayerCount) {
            color = game->GetPlayerColor(GetSlot());
        }
        CGame::BuildTeamPaletteLut(static_cast<uint*>(image->GetPaletteBuffer()), color);
        ArmTeleportTimer();
        ArmSpecialSlotTimers();
    }
}
// !FUNC 0x00417380 END

// !FUNC 0x004173f0 BEGIN
uchar CBulanek::GetCurrentWeaponAmmo() const {
    return GetAmmoForKind(weapon->kind);
}
// !FUNC 0x004173f0 END

// !FUNC 0x00417410 BEGIN
void CBulanek::CopyCollisionRectLocal(RECT* rect) const {
    collision.CopyTo(*rect);
    TranslateRect(rect, collisionOffset);
}
// !FUNC 0x00417410 END

// !FUNC 0x00417460 BEGIN
RECT* CBulanek::OffsetCollisionRectByFacing(const RECT* origin, RECT* rect, int direction) const {
    if (direction >= GameDirection::Up)
        TranslateRect(rect, facingAxis, origin->top);
    else
        TranslateRect(rect, origin->left, facingAxis);
    return rect;
}
// !FUNC 0x00417460 END

// !FUNC 0x004174a0 BEGIN
bool CBulanek::CanDispatchPlayerAction(int action, bool pressed) const {
    if (!IsVisible())
        return false;
    if (action == GameAction::NextWeapon || action == GameAction::Fire)
        return pressed && weapon && weapon->player.IsSuspended();
    return pressed || (action >= 0 && action == player.CurrentTrack());
}
// !FUNC 0x004174a0 END

// !FUNC 0x00417500 BEGIN
void CBulanek::DecrementWeaponAmmo() {
    if (unlimitedAmmo || slot >= GameSlot::PlayerCount)
        return;
    uchar kind = weapon->kind;
    if (kind != CWeapon::Pistol || GetCurrentWeaponAmmo()) {
        if (--ammo[kind] == 0 && kind == CWeapon::Pistol) {
            reloadProgress = 0;
            Scheduler_ResumeSlot(ReloadTimer, -1);
        }
        RefreshHudWeaponStrip();
    }
}
// !FUNC 0x00417500 END

// !FUNC 0x00417570 BEGIN
void CBulanek::CBulanek_ResetAmmoAndPlayReload() {
    if (!(Scheduler_GetEventSlot(ReloadTimer)->flags & EventSlot::Suspended))
        Scheduler_SuspendSlot(ReloadTimer);
    ammo[CWeapon::Pistol] = game->GetMaxAmmoForKind(CWeapon::Pistol);
    CDSAudioPlayer::PlayAndRelease(
        CDSAudioBank::TriggerBankSample(CDSAudioPlayer::EffectsChannel, NULL, CDSAudioBank::ReloadSample,
            _Globals::ComputeSpatialPan(&bounds), NULL, true), false);
    if (weapon->kind == CWeapon::Pistol)
        RefreshHudWeaponStrip();
}
// !FUNC 0x00417570 END

// !FUNC 0x004175f0 BEGIN
bool CBulanek::AdaptDisplayRect(CDSRect* rect) {
    if (player.IsSuspended()) {
        if (player.CurrentTrack() >= GameDirection::Up)
            facingAxis = rect->left;
        else
            facingAxis = rect->top;
    }
    return CDSView::AdaptDisplayRect(rect);
}
// !FUNC 0x004175f0 END

// !FUNC 0x00417640 BEGIN
void CBulanek::Render() {
    enum { OverrideOpacity = 4 };
    uint options[5];
    options[0] = 0;
    if (invisible) {
        if (!IsLocalPlayer() || (game->PlayerCount() == 1 && slot))
            return;
        options[1] = 0x303030;
        options[0] |= OverrideOpacity;
    }
    if (!invisible && opacity != 100) {
        options[1] = (opacity * 255 / 100) * 0x10101;
        options[0] |= OverrideOpacity;
    }

    ViewRect body(0, 0, 0, 0), destination(0, 0, 0, 0), source(0, 0, 0, 0);
    const CDSImage::Point& size = weapon->currentImage->dimensions;
    destination.topLeft.Set(screenBounds.left + weaponOffset.x, screenBounds.top + weaponOffset.y);
    IDSImage* canvas = dsApp->GetBackBuffer();
    switch (player.CurrentTrack()) {
    case GameDirection::Left:
    case GameDirection::Right:
        if (player.CurrentTrack() == GameDirection::Left)
            destination.bottomRight.Set(destination.topLeft.x + size.x, destination.topLeft.y + size.y / 2 - 7);
        else
            destination.bottomRight.Set(destination.topLeft.x + size.x, destination.topLeft.y + size.y / 2 + 5);
        source.topLeft.Set(0, 0);
        source.bottomRight.y = destination.bottomRight.y - destination.topLeft.y;
        source.bottomRight.x = destination.bottomRight.x - destination.topLeft.x;
        canvas->BlitDispatch(destination.AsRect(), weapon->currentImage, source.AsRect(), options);
        break;
    case GameDirection::Up:
        destination.bottomRight.Set(destination.topLeft.x + size.x, destination.topLeft.y + size.y);
        canvas->BlitDispatch(destination.AsRect(), weapon->currentImage, NULL, options);
        break;
    }

    body.topLeft.Set(screenBounds.left + collisionOffset.x, screenBounds.top + collisionOffset.y);
    body.bottomRight.Set(body.topLeft.x + image->dimensions.x, body.topLeft.y + image->dimensions.y);
    canvas->BlitDispatch(body.AsRect(), image, NULL, options);

    switch (player.CurrentTrack()) {
    case GameDirection::Left:
    case GameDirection::Right:
        destination.topLeft.y += source.bottomRight.y;
        destination.bottomRight.Set(destination.topLeft.x + size.x, destination.topLeft.y - source.bottomRight.y + size.y);
        source.topLeft.y = source.bottomRight.y;
        source.bottomRight.y = size.y;
        canvas->BlitDispatch(destination.AsRect(), weapon->currentImage, source.AsRect(), options);
        break;
    case GameDirection::Down:
        destination.bottomRight.Set(destination.topLeft.x + size.x, destination.topLeft.y + size.y);
        canvas->BlitDispatch(destination.AsRect(), weapon->currentImage, NULL, options);
        break;
    }
}
// !FUNC 0x00417640 END

// !FUNC 0x004178d0 BEGIN
void CBulanek::OnMove(CDSImage::Raster*, const CDSImage::Point* delta) {
    movement = *delta;
}
// !FUNC 0x004178d0 END

// !FUNC 0x004178f0 BEGIN
void CBulanek::OnRegions(CDSImage::Raster*, int, const CDSImage::Region* regions) {
    origin = regions->position;
}
// !FUNC 0x004178f0 END

// !FUNC 0x00417910 BEGIN
void CBulanek::SnapPositionToFacingAxis() {
    player.TM_PauseAndStampClock();
    if (player.CurrentTrack() >= GameDirection::Up)
        SetPosition(facingAxis, bounds.top);
    else
        SetPosition(bounds.left, facingAxis);
}
// !FUNC 0x00417910 END

// !FUNC 0x00417950 BEGIN
void _Globals::TriggerSoundEffect(int sound, uchar kind, const RECT* bounds) {
    if (sound != CWeapon::Silent) {
        CDSAudioBank* bank = NULL;
        if (kind > CWeapon::Shotgun)
            bank = effectsBank;
        CDSAudioPlayer::PlayAndRelease(
            CDSAudioBank::TriggerBankSample(CDSAudioPlayer::EffectsChannel, bank, sound, ComputeSpatialPan(bounds), NULL, true), false);
    }
}
// !FUNC 0x00417950 END

// !FUNC 0x004179c0 BEGIN
void CBulanek::PlayPickupSound(uchar kind, const RECT* bounds) {
    static const int sounds[CWeapon::KindCount] = {
        CWeapon::Silent, CWeapon::ShotgunPickup, CWeapon::MinePickup,
        CWeapon::Silent, CWeapon::MachineGunPickup, CWeapon::RocketPickup
    };
    _Globals::TriggerSoundEffect(sounds[kind], kind, bounds);
}
// !FUNC 0x004179c0 END

// !FUNC 0x00418e90 BEGIN
ClassRegEntry* CBulanek::GetObjectClassTable() {
    return &bulanekClass;
}
// !FUNC 0x00418e90 END

// !FUNC 0x004192b0 BEGIN
bool CBulanek::CheckSlotCollision(uchar targetSlot, int direction) {
    if (game->FirstLocalPlayer())
        return false;
    CGameView* target = gaming->CGaming_GetObjectAtSlotSafe(targetSlot);
    if (!target)
        return false;
    CDSRect gap(0, 0, 0, 0), actor(0, 0, 0, 0);
    target->GetWorldCollisionRect(&gap);
    GetWorldCollisionRect(&actor);
    switch (direction) {
    case GameDirection::Up: gap.top = gap.bottom; gap.bottom = actor.top; break;
    case GameDirection::Down: gap.bottom = gap.top; gap.top = actor.bottom; break;
    case GameDirection::Left: gap.left = gap.right; gap.right = actor.left; break;
    case GameDirection::Right: gap.right = gap.left; gap.left = actor.right; break;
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
    CGaming* world = gaming;
    int count = world->CExplosion_CollectEntitiesInBlastRect(&gap, hits, 1);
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
// !FUNC 0x004192b0 END

// !FUNC 0x004194b0 BEGIN
bool CBulanek::CheckSlotMaskCollisions(uint mask, int direction) {
    if (game->FirstLocalPlayer())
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
// !FUNC 0x004194b0 END

// !FUNC 0x00419560 BEGIN
int CBulanek::GetSpatialBucketKey() const {
    RECT rect = collision;
    TranslateRect(&rect, collisionOffset);
    OffsetCollisionRectByFacing(&bounds, &rect, player.CurrentTrack());
    return rect.bottom;
}
// !FUNC 0x00419560 END

// !FUNC 0x004195c0 BEGIN
RECT* CBulanek::GetWorldCollisionRect(RECT* rect) const {
    CopyCollisionRectLocal(rect);
    return OffsetCollisionRectByFacing(&bounds, rect, player.currentTrack);
}
// !FUNC 0x004195c0 END

// !FUNC 0x00404730 BEGIN
bool CDSRect::Overlaps(const RECT& other) const {
    CDSRect overlap = *this;
    return !overlap.Intersect(other).IsEmpty();
}
// !FUNC 0x00404730 END

// !FUNC 0x00418300 BEGIN
CGameView* CGaming::SpatialQuery(const CDSRect& proposed, const CDSRect& previous, CDSRect* overlap,
                                 bool includePrevious, bool excludeFlagged) {
    CGameView* view = static_cast<CGameView*>(entityRoot->children.GetFirst());
    while (view) {
        if (view->active) {
            view->GetWorldCollisionRect(overlap);
            CDSRect clipped = proposed;
            if (!clipped.Intersect(*overlap).IsEmpty() &&
                (includePrevious || !previous.Overlaps(*overlap)) &&
                (!excludeFlagged || !view->fireThrough))
                return view;
        }
        view = static_cast<CGameView*>(view->nextSibling());
    }
    return 0;
}
// !FUNC 0x00418300 END

// !FUNC 0x004195f0 BEGIN
void CBulanek::ClampMoveRectByCollision(const CDSRect&, CDSRect& proposed,
        CDSRect& hitbox, const CDSRect& previousHitbox) {
    if (!gaming || hitbox == previousHitbox)
        return;
    CDSRect overlap(0, 0, 0, 0);
    bool blocked = false;
    CDSImage::Point before(hitbox.left, hitbox.top);
    CGameView* obstacle = gaming->SpatialQuery(hitbox, previousHitbox, &overlap, false, false);
    int height = parent->Height();
    int width = parent->Width();
    switch (player.CurrentTrack()) {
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
// !FUNC 0x004195f0 END

// !FUNC 0x004197b0 BEGIN
bool CBulanek::SetFacingTrack(int direction, bool play) {
    if (teleporting)
        return false;
    if (!player.IsSuspended()) {
        SnapPositionToFacingAxis();
        player.BeginCurrentTrackPlayback();
    }
    if (player.CurrentTrack() != direction) {
        updatingWeapon = true;
        weapon->SetFacing(direction);
        updatingWeapon = false;
        player.SetCurrentTrack(direction, true);
        Scheduler_FreeSlotIfLive(FireTimer);
    }
    if (!play) {
        if (IsLocalPlayer())
            game->SendPlayerState(slot, direction | PlayerState::Face, &bounds);
    } else {
        player.TM_Play(true);
    }
    return true;
}
// !FUNC 0x004197b0 END

// !FUNC 0x0041a6a0 BEGIN
void* __cdecl CBulanek::CreateObject() {
    return new CBulanek;
}
// !FUNC 0x0041a6a0 END

// !FUNC 0x0041aed0 BEGIN
void CBulanek::QueuePlayback(void* scheduler) {
    CDynPtrArray* entries = static_cast<CDynPtrArray*>(scheduler);
    if (!player.IsSuspended())
        PauseEntry::Append(entries, PauseEntry::Video, &player);
    for (int i = 0; i < TimerCount; ++i) {
        if (Scheduler_GetEventSlot(i) && !(Scheduler_GetEventSlot(i)->flags & EventSlot::Suspended))
            PauseEntry::Append(entries, PauseEntry::Timer, Scheduler_GetEventSlot(i));
    }
    CWeapon* current = weapon;
    if (!current->player.IsSuspended())
        PauseEntry::Append(entries, PauseEntry::Video, &weapon->player);
}
// !FUNC 0x0041aed0 END

// !FUNC 0x0041af70 BEGIN
bool CBulanek::StepMovementAndCollision() {
    const CDSImage::Point& weaponSize = weapon->currentImage->dimensions;
    const CDSImage::Point& bodySize = image->dimensions;
    CDSRect weaponRect(0, 0, weaponSize.x, weaponSize.y);
    CDSRect bodyRect(0, 0, bodySize.x, bodySize.y);
    CDSRect composite(0, 0, 0, 0);
    CDSRect previousCollision(0, 0, 0, 0);
    bodyRect.Offset(weapon->origin.x - origin.x, weapon->origin.y - origin.y);
    composite = weaponRect;
    composite.Union(bodyRect);

    CDSImage::Point nextOffset(bodyRect.left - composite.left, bodyRect.top - composite.top);
    weaponOffset.Set(-composite.left, -composite.top);
    CDSImage::Point position;
    position.y = bounds.top + collisionOffset.y + movement.y - nextOffset.y;
    position.x = bounds.left + collisionOffset.x + movement.x - nextOffset.x;
    const int bottom = composite.bottom - composite.top + position.y;
    const int right = composite.right - composite.left + position.x;
    composite.BottomRight().Set(right, bottom);
    composite.SetOrigin(position);

    CopyCollisionRectLocal(&previousCollision);
    collisionOffset = nextOffset;
    movement.Set(0, 0);
    CopyCollisionRectLocal(&weaponRect);
    OffsetCollisionRectByFacing(&bounds, &previousCollision, previousFacing);
    previousFacing = player.CurrentTrack();
    if (player.IsSuspended()) {
        if (previousFacing >= GameDirection::Up)
            facingAxis = composite.left;
        else
            facingAxis = composite.top;
    }
    OffsetCollisionRectByFacing(&composite, &weaponRect, previousFacing);
    ClampMoveRectByCollision(bounds, composite, weaponRect, previousCollision);
    if (!AdaptDisplayRect(&composite))
        Invalidate(NULL, false);
    return true;
}
// !FUNC 0x0041af70 END

// !FUNC 0x0041b180 BEGIN
void CBulanek::OnDirty(CDSImage::Raster*, const RECT*, uint) {
    StepMovementAndCollision();
}
// !FUNC 0x0041b180 END

// !FUNC 0x0041db00 BEGIN
bool CBulanek::TeleportTo(int x, int y, bool force) {
    if (death || teleporting || !gaming || gaming->MissingFlags(Modal) || !(viewFlags & Visible))
        return false;
    bool started = gaming->CreateTeleportPair(this, x, y, force);
    if (started) {
        CDSAudioPlayer::PlayAndRelease(
            CDSAudioBank::TriggerBankSample(CDSAudioPlayer::EffectsChannel, NULL, CDSAudioBank::TeleportSample,
                _Globals::ComputeSpatialPan(&bounds), NULL, true), false);
        if (IsSpecialSlot())
            SetFacingTrack(player.CurrentTrack(), false);
        teleporting = true;
        ArmTeleportTimer();
    }
    return started;
}
// !FUNC 0x0041db00 END

// !FUNC 0x0041ea90 BEGIN
void CBulanek::EquipWeapon(uchar kind) {
    if (IsVampireSlot() || IsScriptOpponentSlot())
        return;
    if (weapon) {
        weapon->ReleaseObject();
        weapon = NULL;
    }
    weapon = new CWeapon(this, kind, static_cast<uchar>(player.CurrentTrack()));
    StepMovementAndCollision();
    if (IsLocalPlayer())
        game->SendPickup(slot, kind);
    if (slot > GameSlot::LastPlayer) {
        for (uchar i = 0; i < CWeapon::KindCount; ++i)
            ammo[i] = game->GetMaxAmmoForKind(i);
    }
    RefreshHudWeaponStrip();
}
// !FUNC 0x0041ea90 END

// !FUNC 0x0041eca0 BEGIN
void CBulanek::CycleWeaponPickup() {
    uchar current = weapon->kind;
    uchar next = current + 1;
    while (current != next) {
        if (next == gaming->weaponCount)
            next = CWeapon::Pistol;
        if (ammo[next] || next == CWeapon::Pistol)
            break;
        ++next;
    }
    if (current != next)
        EquipWeapon(next);
}
// !FUNC 0x0041eca0 END

// !FUNC 0x0041ed10 BEGIN
void CBulanek::SyncWeaponFromSpawner() {
    uchar kind = static_cast<uchar>(gaming->weaponCount);
    while (kind--) {
        if (ammo[kind] || kind == CWeapon::Pistol)
            break;
    }
    if (kind != weapon->kind)
        EquipWeapon(kind);
}
// !FUNC 0x0041ed10 END

// !FUNC 0x0041f770 BEGIN
void CBulanek::Respawn(bool remote, uchar direction, const int* position) {
    if (death) {
        gaming->UnregisterAndRemoveObject(death);
        death->ReleaseObject();
        death = NULL;
    }
    if (risingGhost) {
        gaming->UnregisterAndRemoveObject(risingGhost);
        risingGhost->ReleaseObject();
        risingGhost = NULL;
    }
    Show();
    active = true;
    if (remote) {
        SetPosition(position[0], position[1]);
        SetFacingTrack(direction, false);
    } else {
        if (slot > GameSlot::LastPlayer)
            EquipWeapon(rand() * 101 / (RAND_MAX + 1) < 10 ? CWeapon::Shotgun : CWeapon::Pistol);
        gaming->PlaceAtSafeLocation(this);
        CDSImage::Point spawn(bounds.left, bounds.top);
        SetFacingTrack(direction, false);
        game->SendRespawn(slot, direction, &spawn);
        ArmTeleportTimer();
    }
    CDSAudioPlayer::PlayAndRelease(CDSAudioBank::TriggerBankSample(
        CDSAudioPlayer::EffectsChannel, NULL, GetSpawnQuipSlot(), _Globals::ComputeSpatialPan(&bounds), NULL, true), false);
    if (IsVampireSlot()) {
        opacity = 0;
        if (Scheduler_GetEventSlot(FadeTimer)->flags & EventSlot::Suspended)
            Scheduler_ResumeSlot(FadeTimer, -1);
        Invalidate(NULL, false);
    }
}
// !FUNC 0x0041f770 END

// !FUNC 0x0041f900 BEGIN
void CBulanek::OnDeath(uchar attacker, uchar flags) {
    hitsRemaining = maxHits;
    if (IsVampireSlot())
        flags |= CDeath::Blast;
    opacity = 100;
    if (IsVampireSlot() && Scheduler_GetEventSlot(FadeTimer) &&
            !(Scheduler_GetEventSlot(FadeTimer)->flags & EventSlot::Suspended))
        Scheduler_SuspendSlot(FadeTimer);
    Hide();
    CGaming* arena = gaming;
    active = false;
    lastAttacker = attacker;
    int sample = DeathSample;
    if (arena->GetWeaponKindAtSlot(attacker) == CWeapon::Shotgun)
        sample = ShotgunDeathSample;
    ++deathCount;
    ReleaseAudioPlayerRef(hitQuip);
    if (flags & CDeath::Blast) {
        arena->SendScriptEvent(lastAttacker, GameEvent::HitQuip, 0, 0);
        lastAttacker = GameSlot::None;
    } else {
        deathSound = CDSAudioBank::TriggerBankSample(CDSAudioPlayer::EffectsChannel, NULL, sample,
            _Globals::ComputeSpatialPan(&bounds), this, true);
        CDSAudioPlayer::PlayAndRelease(deathSound, false);
    }
    death = new CDeath(this, GetGaming(), flags);
    death->BindAnimation();
    arena->CGaming_AddEntity(death, GameLayer::ByDepth);
    if (IsVampireSlot()) {
        risingGhost = new CDeath2(this, GetGaming());
        risingGhost->BindAnimation();
        arena->CGaming_AddEntity(risingGhost, GameLayer::ByDepth);
    }
    FinishTeleport();
    if (slot > GameSlot::LastPlayer && !IsVampireSlot() && !IsScriptOpponentSlot() &&
            !(Scheduler_GetEventSlot(TeleportTimer)->flags & EventSlot::Suspended))
        Scheduler_SuspendSlot(TeleportTimer);
    if (!zones[GameDirection::Left] && IsLocalPlayer() && weapon->kind != CWeapon::Pistol)
        EquipWeapon(CWeapon::Pistol);
    if (holdsSpecialPickup)
        arena->SpawnSpecialPickupIfAllowed(false);
    holdsSpecialPickup = false;
    for (uchar i = CWeapon::KindCount - 1; i; --i)
        ammo[i] = 0;
    gaming->UpdateRoundState(this);
}
// !FUNC 0x0041f900 END

// !FUNC 0x0041fb90 BEGIN
static inline CDSRect MakeZoneBounds(int left, int top, int right, int bottom) {
    CDSRect area;
    area.bottom = bottom;
    area.right = right;
    area.SetOrigin(left, top);
    return area;
}

void CBulanek::CDSView_SetRect(CDSRect* rect) {
    CDSView::CDSView_SetRect(rect);
    if (gaming)
        gaming->TickPlayerCollisions(this);
    if (zones[GameDirection::Left]) {
        CDSRect area(0, 0, 0, 0);
        GetWorldCollisionRect(&area);
        zones[GameDirection::Up]->bounds = MakeZoneBounds(area.left, 0, area.right, area.top);
        zones[GameDirection::Down]->bounds = MakeZoneBounds(area.left, area.bottom, area.right, GameArea::Bottom);
        zones[GameDirection::Left]->bounds = MakeZoneBounds(0, area.top, area.left, area.bottom);
        zones[GameDirection::Right]->bounds = MakeZoneBounds(area.right, area.top, GameArea::Right, area.bottom);
        if (gaming) {
            for (int i = 0; i < GameDirection::Count; ++i)
                gaming->UpdateTraceAreas(zones[i]);
        }
    }
}
// !FUNC 0x0041fb90 END

// !FUNC 0x0041fca0 BEGIN
void CBulanek::UpdateFacingAxisAfterTeleport() {
    if (player.CurrentTrack() >= GameDirection::Up) {
        facingAxis = bounds.left;
        return;
    }
    if (facingAxis != bounds.top) {
        facingAxis = bounds.top;
        gaming->TickPlayerCollisions(this);
    }
}
// !FUNC 0x0041fca0 END

// !FUNC 0x004208c0 BEGIN
void CBulanek::TriggerPrimaryActionAndBroadcast() {
    if (!(viewFlags & Visible))
        return;
    CWeapon* current = weapon;
    if (current->player.IsSuspended()) {
        weapon->DispatchAction();
        if (IsLocalPlayer())
            game->SendPlayerFire(slot);
    }
}
// !FUNC 0x004208c0 END

// !FUNC 0x00420910 BEGIN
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
        player.BeginCurrentTrackPlayback();
        if (IsLocalPlayer())
            game->SendPlayerState(slot, action + PlayerState::Stop, &bounds);
    }
}
// !FUNC 0x00420910 END

// !FUNC 0x00420a90 BEGIN
void CBulanek::TryBotRandomAction() {
    if (!IsLocalPlayer())
        return;
    CWeapon* current = weapon;
    if (!current->player.IsSuspended())
        return;
    if (rand() * 13 / (RAND_MAX + 1) == 0 &&
            !player.IsSuspended()) {
        ApplyAction(player.CurrentTrack(), false);
        return;
    }
    int direction = rand() * GameDirection::Count / (RAND_MAX + 1);
    if (CanDispatchPlayerAction(direction, true))
        ApplyAction(direction, true);
}
// !FUNC 0x00420a90 END

// !FUNC 0x00422470 BEGIN
void CBulanek::ReleaseAudioPlayerRef(CDSAudioPlayer*& sound) {
    if (sound) {
        sound->ClearReceiver();
        sound->CDSAudioPlayer_Stop(1);
        sound = NULL;
    }
}
// !FUNC 0x00422470 END
