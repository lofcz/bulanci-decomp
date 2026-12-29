#include "CHistoryDlg.h"

// !FUNC 0x00422f70 BEGIN
/* 422F70-423125 001B5 */
void CHistoryDlg::CHistoryDlg_LoadHistoryPage(int param_1) { STUB_BODY(); }
// !FUNC 0x00422f70 END

// !FUNC 0x00423130 BEGIN
/* 423130-42318E 0005E */
uchar CHistoryDlg::CHistoryDlg_OnEvent(ushort param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00423130 END

// !FUNC 0x004231d0 BEGIN
/* 4231D0-423423 00253 */
void* CHistoryDlg::CHistoryDlg_ctor(void* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x004231d0 END

// !FUNC 0x00423430 BEGIN
/* 423430-423436 00006 */
uchar* CHistoryDlg::CHistoryDlg_GetClassTable() {
    return reinterpret_cast<uchar*>(&DAT_004b38d4);
}
// !FUNC 0x00423430 END

// !FUNC 0x00423440 BEGIN
/* 423440-423448 00008 */
uchar CHistoryDlg::CHistoryDlg_ScalarDeletingDtor_thunk_Sub18(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00423440 END

// !FUNC 0x00423450 BEGIN
/* 423450-423458 00008 */
uchar CHistoryDlg::CHistoryDlg_AdjustorThunk04_Dtor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00423450 END

// !FUNC 0x00423460 BEGIN
/* 423460-423468 00008 */
uchar CHistoryDlg::CHistoryDlg_ScalarDeletingDtor_thunk_Sub10(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00423460 END

// !FUNC 0x00423470 BEGIN
/* 423470-423522 000B2 */
// !FUNC 0x00423470 END

// !FUNC 0x00423680 BEGIN
/* 423680-42369E 0001E */
void* CHistoryDlg::CHistoryDlg_ScalarDeletingDtor(uint flags) {
    this->~CHistoryDlg();
    if (flags & 1)
        ::operator delete(this);
    return this;
}
// !FUNC 0x00423680 END

