#include "CRuch.h"
#include "Runtime.h"

// !FUNC 0x00423c20 BEGIN
/* 423C20-423D00 000E0 */
void* CRuch::CRuch_ctor(void* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00423c20 END

// !FUNC 0x00423d00 BEGIN
/* 423D00-423D06 00006 */
uchar* CRuch::CRuch_GetClassTable() {
    return reinterpret_cast<uchar*>(&DAT_004b3950);
}
// !FUNC 0x00423d00 END

// !FUNC 0x00423d10 BEGIN
/* 423D10-423D6A 0005A */
void CRuch::CRuch_dtor(uchar param_1) { STUB_BODY(); }
// !FUNC 0x00423d10 END

// !FUNC 0x00423d70 BEGIN
/* 423D70-423D78 00008 */
uchar CRuch::CRuch_ScalarDeletingDtor_thunk_Sub18(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00423d70 END

// !FUNC 0x00423d80 BEGIN
/* 423D80-423D88 00008 */
uchar CRuch::CRuch_ScalarDeletingDtor_thunk_Sub4(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00423d80 END

// !FUNC 0x00423d90 BEGIN
/* 423D90-423D98 00008 */
uchar CRuch::CRuch_ScalarDeletingDtor_thunk_Sub68(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00423d90 END

// !FUNC 0x00423da0 BEGIN
/* 423DA0-423DA8 00008 */
uchar CRuch::CRuch_ScalarDeletingDtor_thunk_Sub10(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00423da0 END

// !FUNC 0x00423dc0 BEGIN
/* 423DC0-423DDE 0001E */
void* CRuch::CRuch_ScalarDeletingDtor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00423dc0 END

// !FUNC 0x00423de0 BEGIN
/* 423DE0-423E5E 0007E */
void CRuch::Timer::OnTimer(uint) {
    if (Owner()->viewFlags & Visible) {
        Scheduler_SetEventDelayMs(0, Runtime::MSVCRT::_rand() * 4001 / 32768);
        Owner()->Hide();
        const RECT& viewport = DAT_004b3b88->*(&CRuch::bounds);
        int lastColumn = viewport.right - viewport.left - 1;
        Owner()->SetPosition(Runtime::MSVCRT::_rand() * (lastColumn + 1) / 32768, 0);
    } else {
        Scheduler_SetEventDelayMs(0, 100);
        Owner()->Show();
    }
}
// !FUNC 0x00423de0 END

// !FUNC 0x00423e60 BEGIN
/* 423E60-423E95 00035 */
void CRuch::CRuch_Render_DrawVerticalLine(uchar param_1) { STUB_BODY(); }
// !FUNC 0x00423e60 END

