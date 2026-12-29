#include "CBulanek.h"

// !PROLOGUE BEGIN
#include "CGame.h"
#include "CDSApp.h"
#include "CDeath.h"
#include "CDeath2.h"
#include "CGaming.h"
#include "CPanel.h"
#include "CWeapon.h"
#include "CDSClassRegistry.h"
#include "CDSAudioBank.h"
#include "CDSAudioPlayer.h"
#include <stdlib.h>
#include "_Globals.h"

// Hit, spawn and delayed quips use consecutive slots for each voice.
uint DAT_004aef88[4] = { 2, 5, 8, 11 };
uint DAT_004aef98[4] = { 1, 4, 7, 10 };
uint DAT_004aefa8[4] = { 3, 6, 9, 12 };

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
/* 47BB10-47BB35 00025 */
// src: reasoned from the class ID and factory registered at 47BB10.
ClassRegEntry bulanekClass(0x7ec, &DAT_004b3804, CBulanek::CreateObject);
// !FUNC 0x0047bb10 END

// !FUNC 0x0047e1f0 BEGIN
/* 47E1F0-47E1F1 00001 */
// Compiler-generated cleanup for bulanekClass.
// !FUNC 0x0047e1f0 END

// !FUNC 0x0047bb40 BEGIN
/* 47BB40-47BB65 00025 */
// src: reasoned from the cast to IDSUpdated at 4164B0.
CDSInterfaceLink bulanekUpdated(&bulanekClass, &DAT_004b7c40,
    CastClassInterface<CBulanek, IDSUpdated>);
// !FUNC 0x0047bb40 END

// !FUNC 0x004164b0 BEGIN
/* 4164B0-4164C1 00011 */
// CastClassInterface adjusts a non-null CBulanek to its IDSUpdated base.
// !FUNC 0x004164b0 END

// !FUNC 0x0047e200 BEGIN
/* 47E200-47E201 00001 */
// Compiler-generated cleanup for bulanekUpdated.
// !FUNC 0x0047e200 END

// !FUNC 0x0041bf00 BEGIN
/* 41BF00-41BF66 00066 */
// src: reasoned from the weapon subscriber notification at 41BF70.
void CBulanek::CBulanek_SyncWeaponWalkFromTrack() {
    if (!weapon)
        return;
    if (previousWeaponOrigin.x == weapon->origin.x && previousWeaponOrigin.y == weapon->origin.y &&
            previousWeaponImage == weapon->currentImage.image) {
        Invalidate(NULL, false);
        return;
    }
    previousWeaponOrigin = weapon->origin;
    previousWeaponImage = weapon->currentImage.image;
    if (!updatingWeapon)
        StepMovementAndCollision();
}
// !FUNC 0x0041bf00 END

// !FUNC 0x00416490 BEGIN
/* 416490-4164AC 0001C */
// src: reasoned from the slot ranges assigned in 420550 and 41F5D0.
bool CBulanek::IsSpecialSlot() const {
    return IsVampireSlot() || IsScriptOpponentSlot();
}
// !FUNC 0x00416490 END

// !FUNC 0x004165d0 BEGIN
/* 4165D0-416604 00034 */
// src: reasoned from the final teleport callback at 41FF02 and actor death at 41FAD7.
void CBulanek::FinishTeleport() {
    if (teleporting) {
        if (gaming)
            gaming->PostEvent(0x200, 0xf5, reinterpret_cast<uint>(this), 0);
        teleporting = false;
    }
}
// !FUNC 0x004165d0 END

// !FUNC 0x00416610 BEGIN
/* 416610-41662A 0001A */
// src: reasoned from the collect callback at 41A03B.
void CBulanek::SendTeamScoreOnCollect(uint kind) {
    game->SendTeamScoreEvent(kind, slot, false);
}
// !FUNC 0x00416610 END

// !FUNC 0x00416630 BEGIN
/* 416630-41663A 0000A */
// src: reasoned from CWeapon construction at 41DC2E.
uchar CBulanek::GetActiveWeaponKind() const {
    return weapon->kind;
}
// !FUNC 0x00416630 END

// !FUNC 0x00416650 BEGIN
/* 416650-416668 00018 */
// src: reasoned from the corpse callback at 417A90.
bool CBulanek::HasReachedDeathLimit() const {
    return game->HasReachedDeathLimit(GetSlot());
}
// !FUNC 0x00416650 END

// !FUNC 0x00416670 BEGIN
/* 416670-416690 00020 */
// src: reasoned from the sound played during respawn at 41F88C.
uint CBulanek::GetSpawnQuipSlot() const {
    if (IsVampireSlot())
        return 38;
    return DAT_004aef98[quipIndex];
}
// !FUNC 0x00416670 END

// !FUNC 0x00416690 BEGIN
/* 416690-4166B0 00020 */
// src: reasoned from the scheduled sound and the slot table at 4AEFA8.
uint CBulanek::GetDelayedQuipSlot() const {
    if (IsVampireSlot())
        return 40;
    return DAT_004aefa8[quipIndex];
}
// !FUNC 0x00416690 END

// !FUNC 0x004166b0 BEGIN
/* 4166B0-4166D0 00020 */
// src: reasoned from the damage sound and the slot table at 4AEF88.
uint CBulanek::GetHitQuipSlot() const {
    if (IsVampireSlot())
        return 39;
    return DAT_004aef88[quipIndex];
}
// !FUNC 0x004166b0 END

// !FUNC 0x004166d0 BEGIN
/* 4166D0-4166FA 0002A */
// src: reasoned from placement of CDeath and CDeath2 at 41C610 and 41C860.
void CBulanek::GetAnimationAnchor(CDSImage::Point* result) const {
    result->x = collisionOffset.x + origin.x + bounds.left;
    result->y = collisionOffset.y + origin.y + bounds.top;
}
// !FUNC 0x004166d0 END

// !FUNC 0x00416700 BEGIN
/* 416700-416717 00017 */
// src: reasoned from the CPanel call after reload at 4175DF.
void CBulanek::RefreshHudWeaponStrip() {
    if (gaming)
        gaming->scorePanel->UpdatePlayerAmmoStrip(this);
}
// !FUNC 0x00416700 END

// !FUNC 0x00416720 BEGIN
/* 416720-416746 00026 */
// src: reasoned from the check before broadcasting actions in 4208C0.
bool CBulanek::IsLocalPlayer() const {
    if (slot < 4)
        return game->IsLocalPlayerSlot(GetSlot());
    return game->ChatColor() == 0;
}
// !FUNC 0x00416720 END

// !FUNC 0x00417260 BEGIN
/* 417260-4172CC 0006C */
// src: reasoned from the timer set after creating a teleport at 41DBA7.
void CBulanek::ArmTeleportTimer() {
    if (slot > 3 && !IsVampireSlot() && !IsScriptOpponentSlot()) {
        Scheduler_SetEventDelayMs(2, (rand() * 11 / 32768 + 5) * 1000);
        Scheduler_SetEventLastFireMs(2, -1);
        if (Scheduler_GetEventSlot(2)->flags & EventSlot::Suspended)
            Scheduler_ResumeSlot(2, -1);
    }
}
// !FUNC 0x00417260 END

// !FUNC 0x004172d0 BEGIN
/* 4172D0-417375 000A5 */
// src: reasoned from the special slot ranges and timer dispatch in 420B30.
void CBulanek::ArmSpecialSlotTimers() {
    if (IsVampireSlot() || IsScriptOpponentSlot()) {
        Scheduler_SetEventDelayMs(3, (rand() * 10 / 32768 + 1) * 1000);
        Scheduler_SetEventLastFireMs(3, -1);
        if (Scheduler_GetEventSlot(3)->flags & EventSlot::Suspended)
            Scheduler_ResumeSlot(3, -1);
        Scheduler_SetEventDelayMs(4, 2000);
        Scheduler_SetEventLastFireMs(4, -1);
        if (Scheduler_GetEventSlot(4)->flags & EventSlot::Suspended)
            Scheduler_ResumeSlot(4, -1);
    }
}
// !FUNC 0x004172d0 END

// !FUNC 0x00417380 BEGIN
/* 417380-4173E2 00062 */
// src: RTTI CBulanek, CDSView::OnShow override.
void CBulanek::OnShow(uchar shown) {
    CDSView::OnShow(shown);
    if (shown) {
        if (slot < 4) {
            color = game->GetPlayerColor(GetSlot());
        }
        CGame::BuildTeamPaletteLut(static_cast<uint*>(image->GetPaletteBuffer()), color);
        ArmTeleportTimer();
        ArmSpecialSlotTimers();
    }
}
// !FUNC 0x00417380 END

// !FUNC 0x004173f0 BEGIN
/* 4173F0-417401 00011 */
// src: reasoned from the ammunition display at 427D1A.
uchar CBulanek::GetCurrentWeaponAmmo() const {
    return GetAmmoForKind(weapon->kind);
}
// !FUNC 0x004173f0 END

// !FUNC 0x00417410 BEGIN
/* 417410-417454 00044 */
// src: reasoned from the local and world rectangles in 41AF70.
void CBulanek::CopyCollisionRectLocal(RECT* rect) const {
    collision.CopyTo(*rect);
    TranslateRect(rect, collisionOffset);
}
// !FUNC 0x00417410 END

// !FUNC 0x00417460 BEGIN
/* 417460-41749E 0003E */
// src: reasoned from the same axis selection in 417910.
RECT* CBulanek::OffsetCollisionRectByFacing(const RECT* origin, RECT* rect, int direction) const {
    if (direction >= 2)
        TranslateRect(rect, facingAxis, origin->top);
    else
        TranslateRect(rect, origin->left, facingAxis);
    return rect;
}
// !FUNC 0x00417460 END

// !FUNC 0x004174a0 BEGIN
/* 4174A0-4174FA 0005A */
// src: reasoned from the action codes dispatched at 420910.
bool CBulanek::CanDispatchPlayerAction(int action, bool pressed) const {
    if (!IsVisible())
        return false;
    if (action == 5 || action == 4)
        return pressed && weapon && (weapon->player.Scheduler_GetEventSlot(0)->flags & EventSlot::Suspended);
    return pressed || (action >= 0 && action == player.CurrentTrack());
}
// !FUNC 0x004174a0 END

// !FUNC 0x00417500 BEGIN
/* 417500-417562 00062 */
// src: reasoned from the firing path at 41FD2D.
void CBulanek::DecrementWeaponAmmo() {
    if (unlimitedAmmo || slot >= 4)
        return;
    uchar kind = weapon->kind;
    if (kind != 0 || GetCurrentWeaponAmmo()) {
        if (--ammo[kind] == 0 && kind == 0) {
            reloadProgress = 0;
            Scheduler_ResumeSlot(0, -1);
        }
        RefreshHudWeaponStrip();
    }
}
// !FUNC 0x00417500 END

// !FUNC 0x00417570 BEGIN
/* 417570-4175E6 00076 */
// src: reasoned from local timer 420B30 and remote message 4180C0.
void CBulanek::CBulanek_ResetAmmoAndPlayReload() {
    if (!(Scheduler_GetEventSlot(0)->flags & EventSlot::Suspended))
        Scheduler_SuspendSlot(0);
    ammo[0] = game->GetMaxAmmoForKind(0);
    CDSAudioPlayer::PlayAndRelease(
        CDSAudioBank::TriggerBankSample(1, NULL, 0x10, _Globals::ComputeSpatialPan(&bounds), NULL, true), false);
    if (weapon->kind == 0)
        RefreshHudWeaponStrip();
}
// !FUNC 0x00417570 END

// !FUNC 0x004175f0 BEGIN
/* 4175F0-41763C 0004C */
// src: RTTI CBulanek, CDSView::AdaptDisplayRect override at 481E74.
bool CBulanek::AdaptDisplayRect(CDSRect* rect) {
    if (player.Scheduler_GetEventSlot(0)->flags & EventSlot::Suspended) {
        if (player.CurrentTrack() >= 2)
            facingAxis = rect->left;
        else
            facingAxis = rect->top;
    }
    return CDSView::AdaptDisplayRect(rect);
}
// !FUNC 0x004175f0 END

// !FUNC 0x00417640 BEGIN
/* 417640-4178C4 00284 */
// src: reasoned from 4177CB and 4178B7, which draw the split weapon around the body at 417812.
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
    IDSImage* canvas = static_cast<CDSApp*>(DAT_004b3b88)->GetBackBuffer();
    switch (player.CurrentTrack()) {
    case 0:
    case 1:
        if (player.CurrentTrack() == 0)
            destination.bottomRight.Set(destination.topLeft.x + size.x, destination.topLeft.y + size.y / 2 - 7);
        else
            destination.bottomRight.Set(destination.topLeft.x + size.x, destination.topLeft.y + size.y / 2 + 5);
        source.topLeft.Set(0, 0);
        source.bottomRight.y = destination.bottomRight.y - destination.topLeft.y;
        source.bottomRight.x = destination.bottomRight.x - destination.topLeft.x;
        canvas->BlitDispatch(reinterpret_cast<const RECT*>(&destination), weapon->currentImage, reinterpret_cast<const RECT*>(&source), options);
        break;
    case 2:
        destination.bottomRight.Set(destination.topLeft.x + size.x, destination.topLeft.y + size.y);
        canvas->BlitDispatch(reinterpret_cast<const RECT*>(&destination), weapon->currentImage, 0, options);
        break;
    }

    body.topLeft.Set(screenBounds.left + collisionOffset.x, screenBounds.top + collisionOffset.y);
    body.bottomRight.Set(body.topLeft.x + image->dimensions.x, body.topLeft.y + image->dimensions.y);
    canvas->BlitDispatch(reinterpret_cast<const RECT*>(&body), image, 0, options);

    switch (player.CurrentTrack()) {
    case 0:
    case 1:
        destination.topLeft.y += source.bottomRight.y;
        destination.bottomRight.Set(destination.topLeft.x + size.x, destination.topLeft.y - source.bottomRight.y + size.y);
        source.topLeft.y = source.bottomRight.y;
        source.bottomRight.y = size.y;
        canvas->BlitDispatch(reinterpret_cast<const RECT*>(&destination), weapon->currentImage, reinterpret_cast<const RECT*>(&source), options);
        break;
    case 3:
        destination.bottomRight.Set(destination.topLeft.x + size.x, destination.topLeft.y + size.y);
        canvas->BlitDispatch(reinterpret_cast<const RECT*>(&destination), weapon->currentImage, 0, options);
        break;
    }
}
// !FUNC 0x00417640 END

// !FUNC 0x004178d0 BEGIN
/* 4178D0-4178E8 00018 */
// src: RTTI ODSImage, slot at 481DE0 receives movement from 436E80.
void CBulanek::OnMove(CDSImage::Raster*, const CDSImage::Point* delta) {
    movement = *delta;
}
// !FUNC 0x004178d0 END

// !FUNC 0x004178f0 BEGIN
/* 4178F0-417903 00013 */
// src: RTTI ODSImage, slot at 481DE8 receives regions from 436EB0.
void CBulanek::OnRegions(CDSImage::Raster*, int, const CDSImage::Region* regions) {
    origin = regions->position;
}
// !FUNC 0x004178f0 END

// !FUNC 0x00417910 BEGIN
/* 417910-41794F 0003F */
// src: reasoned from the facing change in 4197B0.
void CBulanek::SnapPositionToFacingAxis() {
    player.TM_PauseAndStampClock();
    if (player.CurrentTrack() >= 2)
        SetPosition(facingAxis, bounds.top);
    else
        SetPosition(bounds.left, facingAxis);
}
// !FUNC 0x00417910 END

// !FUNC 0x00417950 BEGIN
/* 417950-417995 00045 */
// src: reasoned from pickup and weapon sound calls at 4179A0 and 4179C0.
void _Globals::TriggerSoundEffect(int sound, uchar kind, const RECT* bounds) {
    if (sound != -1) {
        CDSAudioBank* bank = NULL;
        if (kind > 1)
            bank = effectsBank;
        CDSAudioPlayer::PlayAndRelease(
            CDSAudioBank::TriggerBankSample(1, bank, sound, ComputeSpatialPan(bounds), NULL, true), false);
    }
}
// !FUNC 0x00417950 END

// !FUNC 0x004179c0 BEGIN
/* 4179C0-4179DE 0001E */
// src: reasoned from the pickup table at 481D38 and caller 41EC53.
void CBulanek::PlayPickupSound(uchar kind, const RECT* bounds) {
    static const int sounds[] = {-1, 15, 0, -1, 2, 5};
    _Globals::TriggerSoundEffect(sounds[kind], kind, bounds);
}
// !FUNC 0x004179c0 END

// !FUNC 0x00418e90 BEGIN
/* 418E90-418E96 00006 */
// src: RTTI CBulanek, vtable 481E54.
ClassRegEntry* CBulanek::GetObjectClassTable() {
    return &bulanekClass;
}
// !FUNC 0x00418e90 END

// !FUNC 0x004192b0 BEGIN
/* 4192B0-4194AC 001FC */
// src: reasoned from the three direction tables at 41947C, 41948C and 41949C.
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
    case 2: gap.top = gap.bottom; gap.bottom = actor.top; break;
    case 3: gap.bottom = gap.top; gap.top = actor.bottom; break;
    case 0: gap.left = gap.right; gap.right = actor.left; break;
    case 1: gap.right = gap.left; gap.left = actor.right; break;
    }
    switch (direction) {
    case 2:
    case 3:
        gap.left = gap.left > actor.left ? gap.left : actor.left;
        gap.right = gap.right > actor.right ? actor.right : gap.right;
        break;
    case 0:
    case 1:
        gap.top = gap.top > actor.top ? gap.top : actor.top;
        gap.bottom = gap.bottom > actor.bottom ? actor.bottom : gap.bottom;
        break;
    }
    const CDSRect initial = gap;
    CGameView* hits[64];
    // Q14: the arena reference is taken after both virtual collision queries.
    CGaming* world = gaming;
    int count = world->CExplosion_CollectEntitiesInBlastRect(&gap, hits, 1);
    for (int i = 0; i < count; ++i) {
        CDSRect hit(0, 0, 0, 0);
        hits[i]->GetWorldCollisionRect(&hit);
        gap.Union(hit);
    }
    switch (direction) {
    case 2:
    case 3:
        if (initial.left != gap.left && initial.right != gap.right)
            return false;
        // Vertical movement also tests the span along the direction of travel.
    case 0:
    case 1:
        if (initial.top != gap.top && initial.bottom != gap.bottom)
            return false;
    }
    return true;
}
// !FUNC 0x004192b0 END

// !FUNC 0x004194b0 BEGIN
/* 4194B0-419525 00075 */
// src: reasoned from the timer and event masks at 420B30 and 420D40.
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
/* 419560-4195B9 00059 */
// src: RTTI CBulanek, vtable 481EC8. The lower edge determines depth.
int CBulanek::GetSpatialBucketKey() const {
    RECT rect = collision;
    TranslateRect(&rect, collisionOffset);
    OffsetCollisionRectByFacing(&bounds, &rect, player.CurrentTrack());
    return rect.bottom;
}
// !FUNC 0x00419560 END

// !FUNC 0x004195c0 BEGIN
/* 4195C0-4195E6 00026 */
// src: RTTI CBulanek, vtable 481EC4, corresponding to CGameView at 417210.
RECT* CBulanek::GetWorldCollisionRect(RECT* rect) const {
    CopyCollisionRectLocal(rect);
    return OffsetCollisionRectByFacing(&bounds, rect, player.currentTrack);
}
// !FUNC 0x004195c0 END

// Q14: Keep the collision queries together so VC8 can see that neither
// hitbox reference escapes through SpatialQuery or Overlaps.
// !FUNC 0x00404730 BEGIN
/* 404730-40478F 0005F */
// src: reasoned from the spatial query in 418300.
bool CDSRect::Overlaps(const RECT& other) const {
    CDSRect overlap = *this;
    return !overlap.Intersect(other).IsEmpty();
}
// !FUNC 0x00404730 END

// !FUNC 0x00418300 BEGIN
/* 418300-4183C1 000C1 */
CGameView* CGaming::SpatialQuery(const CDSRect& proposed, const CDSRect& previous, CDSRect* overlap,
                                 bool includePrevious, bool excludeFlagged) {
    CGameView* view = static_cast<CGameView*>(entityRoot->children.GetFirst());
    while (view) {
        if (view->active) {
            view->GetWorldCollisionRect(overlap);
            CDSRect clipped = proposed;
            if (!clipped.Intersect(*overlap).IsEmpty() &&
                (includePrevious || !previous.Overlaps(*overlap)) &&
                (!excludeFlagged || !view->state6A))
                return view;
        }
        view = static_cast<CGameView*>(view->nextSibling());
    }
    return 0;
}
// !FUNC 0x00418300 END

// !FUNC 0x004195f0 BEGIN
/* 4195F0-4197AC 001BC */
// src: reasoned from the movement update at 41AF70. A collision stops travel
// along the current axis and posts event 102h for the special slots.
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
    case 2: {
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
    case 0: {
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
    case 3: {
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
    case 1: {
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
        PostEvent(0x200, 0x102, 0, 0);
}
// !FUNC 0x004195f0 END

// !FUNC 0x004197b0 BEGIN
/* 4197B0-41986E 000BE */
// src: reasoned from the direction updates at 420910 and 41DB99.
bool CBulanek::SetFacingTrack(int direction, bool play) {
    if (teleporting)
        return false;
    if (!(player.Scheduler_GetEventSlot(0)->flags & EventSlot::Suspended)) {
        SnapPositionToFacingAxis();
        player.BeginCurrentTrackPlayback();
    }
    if (player.CurrentTrack() != direction) {
        updatingWeapon = true;
        weapon->SetFacing(direction);
        updatingWeapon = false;
        player.SetCurrentTrack(direction, 1);
        Scheduler_FreeSlotIfLive(1);
    }
    if (!play) {
        if (IsLocalPlayer())
            game->SendPlayerState(slot, direction | 8, &bounds);
    } else {
        player.TM_Play(1);
    }
    return true;
}
// !FUNC 0x004197b0 END

// !FUNC 0x0041a6a0 BEGIN
/* 41A6A0-41A707 00067 */
// src: reasoned from the class registration at 47BB10 and allocation of 19Ch.
void* __cdecl CBulanek::CreateObject() {
    return new CBulanek;
}
// !FUNC 0x0041a6a0 END

// !FUNC 0x0041aed0 BEGIN
/* 41AED0-41AF6F 0009F */
// src: RTTI CBulanek, slot 481ECC. The queue holds video players and timer slots.
void CBulanek::QueuePlayback(void* scheduler) {
    CDynPtrArray* entries = static_cast<CDynPtrArray*>(scheduler);
    if (!(player.Scheduler_GetEventSlot(0)->flags & EventSlot::Suspended))
        PauseEntry::Append(entries, PauseEntry::Video, &player);
    for (int i = 0; i < 6; ++i) {
        if (Scheduler_GetEventSlot(i) && !(Scheduler_GetEventSlot(i)->flags & EventSlot::Suspended))
            PauseEntry::Append(entries, PauseEntry::Timer, Scheduler_GetEventSlot(i));
    }
    // Q14: The slot is queried on the current weapon, then the owner supplies the player to queue.
    CWeapon* current = weapon;
    if (!(current->player.Scheduler_GetEventSlot(0)->flags & EventSlot::Suspended))
        PauseEntry::Append(entries, PauseEntry::Video, &weapon->player);
}
// !FUNC 0x0041aed0 END

// !FUNC 0x0041af70 BEGIN
/* 41AF70-41B173 00203 */
// src: reasoned from image and weapon adjustments at 41B180 and 41BF00.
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
    if (player.Scheduler_GetEventSlot(0)->flags & EventSlot::Suspended) {
        if (previousFacing >= 2)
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
/* 41B180-41B18E 0000E */
// src: RTTI CBulanek, ODSImage notification through the secondary vtable.
void CBulanek::OnDirty(CDSImage::Raster*, const RECT*, uint) {
    StepMovementAndCollision();
}
// !FUNC 0x0041b180 END

// !FUNC 0x0041db00 BEGIN
/* 41DB00-41DBB9 000B9 */
// src: reasoned from the source and destination effects created at 41D090.
bool CBulanek::TeleportTo(int x, int y, bool force) {
    if (death || teleporting || !gaming || gaming->MissingFlags(Modal) || !(viewFlags & Visible))
        return false;
    bool started = gaming->CreateTeleportPair(this, x, y, force);
    if (started) {
        CDSAudioPlayer::PlayAndRelease(
            CDSAudioBank::TriggerBankSample(1, NULL, 0x24, _Globals::ComputeSpatialPan(&bounds), NULL, true), false);
        if (IsSpecialSlot())
            SetFacingTrack(player.CurrentTrack(), false);
        teleporting = true;
        ArmTeleportTimer();
    }
    return started;
}
// !FUNC 0x0041db00 END

// !FUNC 0x0041ea90 BEGIN
/* 41EA90-41EB9D 0010D */
// src: reasoned from the CWeapon allocation and pickup broadcast in 41EA90.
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
    if (slot > 3) {
        for (uchar i = 0; i < 6; ++i)
            ammo[i] = game->GetMaxAmmoForKind(i);
    }
    RefreshHudWeaponStrip();
}
// !FUNC 0x0041ea90 END

// !FUNC 0x0041eca0 BEGIN
/* 41ECA0-41ED01 00061 */
// src: reasoned from the weapon selection action in 420910.
void CBulanek::CycleWeaponPickup() {
    uchar current = weapon->kind;
    uchar next = current + 1;
    while (current != next) {
        if (next == gaming->weaponCount)
            next = 0;
        if (ammo[next] || !next)
            break;
        ++next;
    }
    if (current != next)
        EquipWeapon(next);
}
// !FUNC 0x0041eca0 END

// !FUNC 0x0041ed10 BEGIN
/* 41ED10-41ED51 00041 */
// src: reasoned from the empty-weapon notification 0xD9 at 42150A.
void CBulanek::SyncWeaponFromSpawner() {
    uchar kind = static_cast<uchar>(gaming->weaponCount);
    while (kind--) {
        if (ammo[kind] || !kind)
            break;
    }
    if (kind != weapon->kind)
        EquipWeapon(kind);
}
// !FUNC 0x0041ed10 END

// !FUNC 0x0041f770 BEGIN
/* 41F770-41F8F2 00182 */
// src: reasoned from local and network respawn requests at 420480 and 420510.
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
        if (slot > 3)
            EquipWeapon(rand() * 101 / 32768 < 10);
        gaming->PlaceAtSafeLocation(this);
        CDSImage::Point spawn(bounds.left, bounds.top);
        SetFacingTrack(direction, false);
        game->SendRespawn(slot, direction, &spawn);
        ArmTeleportTimer();
    }
    CDSAudioPlayer::PlayAndRelease(CDSAudioBank::TriggerBankSample(
        1, NULL, GetSpawnQuipSlot(), _Globals::ComputeSpatialPan(&bounds), NULL, true), false);
    if (IsVampireSlot()) {
        opacity = 0;
        if (Scheduler_GetEventSlot(5)->flags & EventSlot::Suspended)
            Scheduler_ResumeSlot(5, -1);
        Invalidate(NULL, false);
    }
}
// !FUNC 0x0041f770 END

// !FUNC 0x0041f900 BEGIN
/* 41F900-41FB8E 0028E */
// src: reasoned from the hit event at 420D94 and the two animation factories.
void CBulanek::OnDeath(uchar attacker, uchar flags) {
    hitsRemaining = maxHits;
    if (IsVampireSlot())
        flags |= 0x80;
    opacity = 100;
    if (IsVampireSlot() && Scheduler_GetEventSlot(5) &&
            !(Scheduler_GetEventSlot(5)->flags & EventSlot::Suspended))
        Scheduler_SuspendSlot(5);
    Hide();
    CGaming* arena = gaming;
    active = false;
    lastAttacker = attacker;
    int sample = 23;
    if (arena->GetWeaponKindAtSlot(attacker) == 1)
        sample = 22;
    ++deathCount;
    ReleaseAudioPlayerRef(voice);
    if (flags & 0x80) {
        arena->SendScriptEvent(lastAttacker, 0xdb, 0, 0);
        lastAttacker = 0xff;
    } else {
        deathSound = CDSAudioBank::TriggerBankSample(1, NULL, sample,
            _Globals::ComputeSpatialPan(&bounds), this, true);
        CDSAudioPlayer::PlayAndRelease(deathSound, false);
    }
    death = new CDeath(this, GetGaming(), flags);
    death->BindAnimation();
    arena->CGaming_AddEntity(death, 1);
    if (IsVampireSlot()) {
        risingGhost = new CDeath2(this, GetGaming());
        risingGhost->BindAnimation();
        arena->CGaming_AddEntity(risingGhost, 1);
    }
    FinishTeleport();
    if (slot > 3 && !IsVampireSlot() && !IsScriptOpponentSlot() &&
            !(Scheduler_GetEventSlot(2)->flags & EventSlot::Suspended))
        Scheduler_SuspendSlot(2);
    if (!zones[0] && IsLocalPlayer() && weapon->kind)
        EquipWeapon(0);
    if (holdsSpecialPickup)
        arena->SpawnSpecialPickupIfAllowed(false);
    holdsSpecialPickup = false;
    for (uchar i = 5; i; --i)
        ammo[i] = 0;
    gaming->UpdateRoundState(this);
}
// !FUNC 0x0041f900 END

// !FUNC 0x0041fb90 BEGIN
/* 41FB90-41FCA0 00110 */
// src: RTTI CBulanek, vtable 481E80. Four danger zones extend to the playfield edges.
// Q14: build the far corner bottom first, then set the origin for each trace area.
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
    if (zones[0]) {
        CDSRect area(0, 0, 0, 0);
        GetWorldCollisionRect(&area);
        zones[2]->bounds = MakeZoneBounds(area.left, 0, area.right, area.top);
        zones[3]->bounds = MakeZoneBounds(area.left, area.bottom, area.right, 515);
        zones[0]->bounds = MakeZoneBounds(0, area.top, area.left, area.bottom);
        zones[1]->bounds = MakeZoneBounds(area.right, area.top, 799, area.bottom);
        if (gaming) {
            for (int i = 0; i < 4; ++i)
                gaming->UpdateTraceAreas(zones[i]);
        }
    }
}
// !FUNC 0x0041fb90 END

// !FUNC 0x0041fca0 BEGIN
/* 41FCA0-41FCD1 00031 */
// src: reasoned from the teleport callback at 41FF81 and facing axis at 417910.
void CBulanek::UpdateFacingAxisAfterTeleport() {
    if (player.CurrentTrack() >= 2) {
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
/* 4208C0-420907 00047 */
// src: reasoned from 420910 and the 0x0E player action packet.
void CBulanek::TriggerPrimaryActionAndBroadcast() {
    if (!(viewFlags & Visible))
        return;
    CWeapon* current = weapon;
    if (current->player.Scheduler_GetEventSlot(0)->flags & EventSlot::Suspended) {
        weapon->DispatchAction();
        if (IsLocalPlayer())
            game->SendPlayerFire(slot);
    }
}
// !FUNC 0x004208c0 END

// !FUNC 0x00420910 BEGIN
/* 420910-4209A5 00095 */
// src: reasoned from the local dispatch and received state packet at 4209B0 and 4209F0.
void CBulanek::ApplyAction(int action, bool pressed) {
    if (pressed) {
        if (action == 5)
            CycleWeaponPickup();
        else if (action == 4)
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
            game->SendPlayerState(slot, action + 4, &bounds);
    }
}
// !FUNC 0x00420910 END

// !FUNC 0x00420a90 BEGIN
/* 420A90-420B24 00094 */
// src: reasoned from 420B30 and the two random choices in 420A90.
void CBulanek::TryBotRandomAction() {
    if (!IsLocalPlayer())
        return;
    // Q14: Use the same current-weapon lookup as the action dispatcher.
    CWeapon* current = weapon;
    if (!(current->player.Scheduler_GetEventSlot(0)->flags & EventSlot::Suspended))
        return;
    if (rand() * 13 / 32768 == 0 &&
            !(player.Scheduler_GetEventSlot(0)->flags & EventSlot::Suspended)) {
        ApplyAction(player.CurrentTrack(), false);
        return;
    }
    int direction = rand() * 4 / 32768;
    if (CanDispatchPlayerAction(direction, true))
        ApplyAction(direction, true);
}
// !FUNC 0x00420a90 END

// !FUNC 0x00422470 BEGIN
/* 422470-422493 00023 */
// src: reasoned from the three receiver references released in 41ADB0.
void CBulanek::ReleaseAudioPlayerRef(CDSAudioPlayer*& sound) {
    if (sound) {
        sound->ClearReceiver();
        sound->CDSAudioPlayer_Stop(1);
        sound = NULL;
    }
}
// !FUNC 0x00422470 END

