#include "CMina.h"

// !FUNC 0x00416790 BEGIN
/* 416790-4167C7 00037 */
uchar CMina::CMina_RenderAnimFrame(char param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00416790 END

// !FUNC 0x00419f70 BEGIN
/* 419F70-419FCA 0005A */
uchar CMina::CMina_CheckTraceAreasForSlot(uint* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00419f70 END

// !FUNC 0x00419fd0 BEGIN
/* 419FD0-41A01C 0004C */
void CMina::CMina_UpdateTraceAreas(void* param_1) { STUB_BODY(); }
// !FUNC 0x00419fd0 END

// !FUNC 0x0041a990 BEGIN
/* 41A990-41AA26 00096 */
uchar CMina::CMina_DefaultCtor(uchar param_1, uint param_2) { STUB_BODY(); return 0; }
// !FUNC 0x0041a990 END

// !FUNC 0x0041aa30 BEGIN
/* 41AA30-41AA36 00006 */
uchar* CMina::CMina_GetClassTable() {
    return reinterpret_cast<uchar*>(&DAT_004b384c);
}
// !FUNC 0x0041aa30 END

// !FUNC 0x0041aa50 BEGIN
/* 41AA50-41AA5B 0000B */
uchar CMina::CMina_ScalarDeletingDtor_thunk_Subf0(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0041aa50 END

// !FUNC 0x0041aa60 BEGIN
/* 41AA60-41AA68 00008 */
uchar CMina::CMina_ScalarDeletingDtor_thunk_Sub18(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0041aa60 END

// !FUNC 0x0041aa70 BEGIN
/* 41AA70-41AA7B 0000B */
uchar CMina::CMina_ScalarDeletingDtor_thunk_Sub98(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0041aa70 END

// !FUNC 0x0041aa80 BEGIN
/* 41AA80-41AA8B 0000B */
uchar CMina::CMina_IdentityCast_Subec(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0041aa80 END

// !FUNC 0x0041aa90 BEGIN
/* 41AA90-41AA98 00008 */
uchar CMina::CMina_AdjustOffsetDtor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0041aa90 END

// !FUNC 0x0041aaa0 BEGIN
/* 41AAA0-41AAAB 0000B */
uchar CMina::CMina_ReleaseViaVtable_Subf0(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0041aaa0 END

// !FUNC 0x0041aab0 BEGIN
/* 41AAB0-41AABB 0000B */
uchar CMina::CMina_ScalarDeletingDtor_thunk_Sub88(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0041aab0 END

// !FUNC 0x0041aac0 BEGIN
/* 41AAC0-41AAC8 00008 */
uchar CMina::CMina_ScalarDeletingDtor_thunk_Sub10(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0041aac0 END

// !FUNC 0x0041b210 BEGIN
/* 41B210-41B24D 0003D */
uchar CMina::CMina_OnSchedulerHook(void* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0041b210 END

// !FUNC 0x0041b4a0 BEGIN
/* 41B4A0-41B500 00060 */
uchar CMina::CMina_ReleaseDangerZoneNode(void* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0041b4a0 END

// !FUNC 0x0041c010 BEGIN
/* 41C010-41C0CB 000BB */
void CMina::CMina_dtor(uchar param_1) { STUB_BODY(); }
// !FUNC 0x0041c010 END

// !FUNC 0x0041c0d0 BEGIN
/* 41C0D0-41C132 00062 */
uchar CMina::CMina_RegisterDangerZone(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0041c0d0 END

// !FUNC 0x0041c530 BEGIN
/* 41C530-41C54E 0001E */
void* CMina::CMina_ScalarDeletingDtor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0041c530 END

// !FUNC 0x0041cb70 BEGIN
/* 41CB70-41CCD3 00163 */
uchar CMina::CMina_Ctor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0041cb70 END

// !FUNC 0x0041cce0 BEGIN
/* 41CCE0-41CE2E 0014E */
uchar CMina::InitMine(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0041cce0 END

// !FUNC 0x0041efb0 BEGIN
/* 41EFB0-41EFD4 00024 */
void CMina::OnEvent(ushort message, uint first, uint* second) {
    switch (message) {
    case 0xf2:
        ExplodeMine();
        break;
    case 0xf3:
        break;
    default:
        CGameView_OnEvent(static_cast<short>(message), first, second);
    }
}
// !FUNC 0x0041efb0 END

