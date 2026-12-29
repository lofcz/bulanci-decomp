#include "CGameTypeDlg.h"

// !FUNC 0x0040aad0 BEGIN
/* 40AAD0-40AAF4 00024 */
void CGameTypeDlg::CGameTypeDlg_RefreshFocusOrEnable() { STUB_BODY(); }
// !FUNC 0x0040aad0 END

// !FUNC 0x0040ab00 BEGIN
/* 40AB00-40AB82 00082 */
void CGameTypeDlg::CGameTypeDlg_OnNotify(short param_1, int param_2, uint param_3) { STUB_BODY(); }
// !FUNC 0x0040ab00 END

// !FUNC 0x0040bc00 BEGIN
/* 40BC00-40BC06 00006 */
uchar* CGameTypeDlg::CGameTypeDlg_GetClassTable() {
    return reinterpret_cast<uchar*>(&DAT_004b35c8);
}
// !FUNC 0x0040bc00 END

// !FUNC 0x0040ee40 BEGIN
/* 40EE40-40EED0 00090 */
CGameTypeDlg* CGameTypeDlg::CreateObject() {
    return new CGameTypeDlg;
}
// !FUNC 0x0040ee40 END

// !FUNC 0x0040d930 BEGIN
/* 40D930-40DF63 00633 */
uchar CGameTypeDlg::CGameTypeDlg_BuildUi(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0040d930 END

