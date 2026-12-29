#include "CBulanek.h"

// !PROLOGUE BEGIN
#include "CGame.h"
#include "CGaming.h"
#include "CPanel.h"
#include "CWeapon.h"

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

// !FUNC 0x0041bf00 BEGIN
/* 41BF00-41BF66 00066 */
void CBulanek::CBulanek_SyncWeaponWalkFromTrack() { STUB_BODY(); }
// !FUNC 0x0041bf00 END

// !FUNC 0x00412a40 BEGIN
/* 412A40-412A74 00034 */
uchar CBulanek::CGame_NetSendDamage_t0c(uchar param_1, uchar param_2) { STUB_BODY(); return 0; }
// !FUNC 0x00412a40 END

// !FUNC 0x00412b10 BEGIN
/* 412B10-412B5D 0004D */
uchar CBulanek::CGame_NetSendPlayerState_t0d(uchar param_1, uchar param_2, ushort* param_3) { STUB_BODY(); return 0; }
// !FUNC 0x00412b10 END

// !FUNC 0x00412c40 BEGIN
/* 412C40-412C6C 0002C */
uchar CBulanek::CGame_NetSendPlayerDie_t11(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00412c40 END

// !FUNC 0x00416490 BEGIN
/* 416490-4164AC 0001C */
// src: reasoned from the slot ranges assigned in 420550 and 41F5D0.
bool CBulanek::IsSpecialSlot() const {
    return IsVampireSlot() || IsScriptOpponentSlot();
}
// !FUNC 0x00416490 END

// !FUNC 0x00416630 BEGIN
/* 416630-41663A 0000A */
// src: reasoned from CWeapon construction at 41DC2E.
uchar CBulanek::GetActiveWeaponKind() const {
    return weapon->kind;
}
// !FUNC 0x00416630 END

// !FUNC 0x00416640 BEGIN
/* 416640-41664F 0000F */
// src: reasoned from the six ammunition counts initialized at 41EB60.
uchar CBulanek::GetAmmoForKind(uchar kind) const {
    return ammo[kind];
}
// !FUNC 0x00416640 END

// !FUNC 0x00416650 BEGIN
/* 416650-416668 00018 */
// src: reasoned from the corpse callback at 417A90.
bool CBulanek::IsAliveForLastMan() const {
    // Q14: Both player queries pass a local byte to CGame.
    uchar player = slot;
    return game->IsPlayerAliveForLastMan(player);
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
    if (slot < 4) {
        // Q14: As in 416650, the local byte is passed by value.
        uchar player = slot;
        return game->IsLocalPlayerSlot(player);
    }
    return game->config.defaults.field5 == 0;
}
// !FUNC 0x00416720 END

// !FUNC 0x00416830 BEGIN
/* 416830-416859 00029 */
uchar CBulanek::CBulanek_PostScriptEvent(uchar param_1, ushort param_2, uint param_3, uint param_4) { STUB_BODY(); return 0; }
// !FUNC 0x00416830 END


// !FUNC 0x004172d0 BEGIN
/* 4172D0-417375 000A5 */
uchar CBulanek::CBulanek_ArmTournamentSchedulerDelays(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x004172d0 END

// !FUNC 0x00417380 BEGIN
/* 417380-4173E2 00062 */
uchar CBulanek::CBulanek_OnShow(char param_1) { STUB_BODY(); return 0; }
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
    *rect = collision;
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
void CBulanek::CBulanek_ResetAmmoAndPlayReload() { STUB_BODY(); }
// !FUNC 0x00417570 END

// !FUNC 0x004175f0 BEGIN
/* 4175F0-41763C 0004C */
uchar CBulanek::CBulanek_AdaptDisplaySize(uint* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x004175f0 END

// !FUNC 0x00417640 BEGIN
/* 417640-4178C4 00284 */
void CBulanek::CBulanek_Draw() { STUB_BODY(); }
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

// !FUNC 0x00417e40 BEGIN
/* 417E40-417E76 00036 */
bool CBulanek::CGaming_IsPlayerSlotOccupied(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00417e40 END

// !FUNC 0x00417f80 BEGIN
/* 417F80-417FAD 0002D */
uint CBulanek::CBulanek_GetKillerGenderByteAtSlot(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00417f80 END



// !FUNC 0x00418e90 BEGIN
/* 418E90-418E96 00006 */
// src: RTTI CBulanek, vtable 481E54.
char** CBulanek::GetObjectClassTable() {
    return reinterpret_cast<char**>(&DAT_004b3734);
}
// !FUNC 0x00418e90 END

// !FUNC 0x00418ea0 BEGIN
/* 418EA0-418EAB 0000B */
uchar CBulanek::CBulanek_DtorScalar_thunk_Sub88(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00418ea0 END

// !FUNC 0x00418eb0 BEGIN
/* 418EB0-418EB8 00008 */
uchar CBulanek::CBulanek_DtorScalar_thunk_Sub10(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00418eb0 END

// !FUNC 0x00418ec0 BEGIN
/* 418EC0-418EC8 00008 */
uchar CBulanek::CBulanek_DtorScalar_thunk_Sub18(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00418ec0 END

// !FUNC 0x00418ee0 BEGIN
/* 418EE0-418EE8 00008 */
uchar CBulanek::CBulanek_DtorScalar_thunk_Sub4(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00418ee0 END

// !FUNC 0x004192b0 BEGIN
/* 4192B0-41947A 001CA */
uint CBulanek::CBulanek_CheckSlotCollision(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x004192b0 END

// !FUNC 0x004194b0 BEGIN
/* 4194B0-4194C7 00017 */
uint CBulanek::CBulanek_TryApplyPickupMask(uint param_1, uint param_2) { STUB_BODY(); return 0; }
// !FUNC 0x004194b0 END

// !FUNC 0x004194c7 BEGIN
/* 4194C7-419525 0005E */
uint CBulanek::CBulanek_CheckSlotMaskCollisions(uint param_1, uint param_2, uint param_3) { STUB_BODY(); return 0; }
// !FUNC 0x004194c7 END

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

// !FUNC 0x004195f0 BEGIN
/* 4195F0-41979A 001AA */
void CBulanek::ClampMoveRectByCollision(const RECT& previous, RECT& proposed, RECT& collision, const RECT& previousCollision) { STUB_BODY(); }
// !FUNC 0x004195f0 END

// !FUNC 0x004197b0 BEGIN
/* 4197B0-41986E 000BE */
uint CBulanek::CBulanek_SetFacingTrack(int param_1, char param_2) { STUB_BODY(); return 0; }
// !FUNC 0x004197b0 END




// !FUNC 0x0041adb0 BEGIN
/* 41ADB0-41AECF 0011F */
uchar CBulanek::CBulanek_dtor(uint* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0041adb0 END

// !FUNC 0x0041aed0 BEGIN
/* 41AED0-41AF6F 0009F */
uchar CBulanek::CBulanek_SchedulerTick(void* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0041aed0 END

// !FUNC 0x0041af70 BEGIN
/* 41AF70-41B173 00203 */
bool CBulanek::StepMovementAndCollision() { STUB_BODY(); return false; }
// !FUNC 0x0041af70 END

// !FUNC 0x0041b180 BEGIN
/* 41B180-41B18E 0000E */
void CBulanek::OnDirty(CDSImage::Raster* image, const RECT* areas, uint count) { STUB_BODY(); }
// !FUNC 0x0041b180 END

// !FUNC 0x0041bc20 BEGIN
/* 41BC20-41BC3E 0001E */
void* CBulanek::CBulanek_DtorScalar(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0041bc20 END

// !FUNC 0x0041c610 BEGIN
/* 41C610-41C857 00247 */
void CBulanek::CBulanek_ResolveAndBindAnimTrack(CDeath* param_1, void* param_2) { STUB_BODY(); }
// !FUNC 0x0041c610 END

// !FUNC 0x0041c860 BEGIN
/* 41C860-41C993 00133 */
void CBulanek::CBulanek_BindDeathTombstoneAnim(CDeath2* param_1) { STUB_BODY(); }
// !FUNC 0x0041c860 END

// !FUNC 0x0041d090 BEGIN
/* 41D090-41D240 001B0 */
uint CBulanek::CBulanek_CreateRespawnTeleportPair(int* param_1, int param_2, int param_3, char param_4) { STUB_BODY(); return 0; }
// !FUNC 0x0041d090 END

// !FUNC 0x0041db00 BEGIN
/* 41DB00-41DBB9 000B9 */
uint CBulanek::CBulanek_OnTakeDamage(int param_1, int param_2, char param_3) { STUB_BODY(); return 0; }
// !FUNC 0x0041db00 END

// !FUNC 0x0041ea90 BEGIN
/* 41EA90-41EB9D 0010D */
uchar CBulanek::CBulanek_ApplyPickupEffect(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0041ea90 END

// !FUNC 0x0041eba0 BEGIN
/* 41EBA0-41ECA0 00100 */
void CBulanek::ApplyPickup(uchar kind, uchar itemSlot) { STUB_BODY(); }
// !FUNC 0x0041eba0 END

// !FUNC 0x0041eca0 BEGIN
/* 41ECA0-41ED01 00061 */
uchar CBulanek::CBulanek_CycleWeaponPickup(void* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0041eca0 END

// !FUNC 0x0041ed10 BEGIN
/* 41ED10-41ED51 00041 */
uchar CBulanek::CBulanek_OnEvent_tD9_SyncWeaponFromSpawner(void* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0041ed10 END

// !FUNC 0x0041f770 BEGIN
/* 41F770-41F8F2 00182 */
void CBulanek::Respawn(bool remote, uchar direction, const int* position) { STUB_BODY(); }
// !FUNC 0x0041f770 END

// !FUNC 0x0041f900 BEGIN
/* 41F900-41FB8E 0028E */
uchar CBulanek::CBulanek_OnDeath(uchar param_1, uchar param_2) { STUB_BODY(); return 0; }
// !FUNC 0x0041f900 END

// !FUNC 0x0041fb90 BEGIN
/* 41FB90-41FCA0 00110 */
void CBulanek::CBulanek_Update(int* param_1) { STUB_BODY(); }
// !FUNC 0x0041fb90 END

// !FUNC 0x004208c0 BEGIN
/* 4208C0-420907 00047 */
void CBulanek::TriggerPrimaryActionAndBroadcast() { STUB_BODY(); }
// !FUNC 0x004208c0 END

// !FUNC 0x00420910 BEGIN
/* 420910-4209A5 00095 */
uchar CBulanek::CBulanek_ApplyAction(int param_1, char param_2) { STUB_BODY(); return 0; }
// !FUNC 0x00420910 END

// !FUNC 0x00420a90 BEGIN
/* 420A90-420B24 00094 */
uchar CBulanek::CBulanek_TryBotRandomAction(void* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00420a90 END

// !FUNC 0x00420b30 BEGIN
/* 420B30-420D21 001F1 */
void CBulanek::CBulanek_WeaponSchedulerCallback(uint param_1) { STUB_BODY(); }
// !FUNC 0x00420b30 END

// !FUNC 0x00420d40 BEGIN
/* 420D40-421185 00445 */
void CBulanek::CBulanek_OnEvent(ushort param_1, uint* param_2, uint* param_3) { STUB_BODY(); }
// !FUNC 0x00420d40 END

// !FUNC 0x00422470 BEGIN
/* 422470-422493 00023 */
void CBulanek::CBulanek_ReleaseAudioPlayerRef(int* param_1) { STUB_BODY(); }
// !FUNC 0x00422470 END










// !FUNC 0x0041e4b0 BEGIN
/* 41E4B0-41EA87 005D7 */
uchar CBulanek::CBulanekCtor(CGame* param_1, uchar param_2, void* param_3, int param_4, void* param_5, int param_6, int param_7, int param_8) { STUB_BODY(); return 0; }
// !FUNC 0x0041e4b0 END

