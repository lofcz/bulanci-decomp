#include "CDeath.h"
#include <stddef.h>

// !FUNC 0x00416650 BEGIN
/* 416650-416668 00018 */
void CDeath::CDeath_UpdateLastManStandingState() { STUB_BODY(); }
// !FUNC 0x00416650 END

// !FUNC 0x00417a40 BEGIN
/* 417A40-417A6F 0002F */
void CDeath::CDeath_IDSAnim_NotifyEvents(uint param_1, int param_2, int param_3) { STUB_BODY(); }
// !FUNC 0x00417a40 END

// !FUNC 0x00417a70 BEGIN
/* 417A70-417A83 00013 */
void CDeath::AnimationListener::UpdateStateFromParams(uint, uint, const int* params) {
    CDeath* owner = reinterpret_cast<CDeath*>(reinterpret_cast<uchar*>(this) - offsetof(CDeath, animation));
    owner->state[0] = params[1];
    owner->state[1] = params[2];
}
// !FUNC 0x00417a70 END

// !FUNC 0x00417a90 BEGIN
/* 417A90-417AE5 00055 */
void CDeath::CDeath_OnCorpseHideRequestRespawn(int param_1) { STUB_BODY(); }
// !FUNC 0x00417a90 END

// !FUNC 0x00419a80 BEGIN
/* 419A80-419A86 00006 */
uchar* CDeath::CDeath_GetClassTable() {
    return reinterpret_cast<uchar*>(&DAT_004b37dc);
}
// !FUNC 0x00419a80 END

// !FUNC 0x0041a860 BEGIN
/* 41A860-41A8B3 00053 */
void CDeath::CDeath_SubobjectCtor() { STUB_BODY(); }
// !FUNC 0x0041a860 END

// !FUNC 0x00419a00 BEGIN
/* 419A00-419A79 00079 */
void* CDeath::CDeath_ctor(CBulanek* param_1, void* param_2, uint param_3) { STUB_BODY(); return 0; }
// !FUNC 0x00419a00 END

