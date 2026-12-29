#include "CBulAnim.h"
#include "_Globals.h"

// !FUNC 0x0040afd0 BEGIN
/* 40AFD0-40B015 00045 */
void CBulAnim::CBulAnim_ApplyTeamPalette(uchar color) {
    uint palette[256];
    for (int i = 0; i < 256; ++i)
        palette[i] = 0xffffffff;
    _Globals::CGame_BuildTeamPaletteLut(palette, color);
    IDSBitmap::SetPalette(palette);
}
// !FUNC 0x0040afd0 END

// !FUNC 0x0040b020 BEGIN
/* 40B020-40B04B 0002B */
void CBulAnim::OnEvent(ushort message, uint first, uint second) {
    if (message == 0xd1) {
        if (team == static_cast<uchar>(first))
            CBulAnim_ApplyTeamPalette(static_cast<uchar>(first >> 8));
    } else {
        CDSView::OnEvent(message, first, second);
    }
}
// !FUNC 0x0040b020 END

// !FUNC 0x0040b830 BEGIN
/* 40B830-40B836 00006 */
uchar* CBulAnim::GetTypeInfo_Sub78() {
    return reinterpret_cast<uchar*>(&DAT_004b8304);
}
// !FUNC 0x0040b830 END

// !FUNC 0x0040b850 BEGIN
/* 40B850-40B86C 0001C */
void CBulAnim::OnShow(uchar shown) {
    CDSView::OnShow(shown);
    IDSAnim::OnShow(shown);
}
// !FUNC 0x0040b850 END

// !FUNC 0x0040b870 BEGIN
/* 40B870-40B876 00006 */
uchar* CBulAnim::PrimaryDtor_thunk() {
    return reinterpret_cast<uchar*>(&DAT_004b35a0);
}
// !FUNC 0x0040b870 END

// !FUNC 0x0040b880 BEGIN
/* 40B880-40B888 00008 */
uchar CBulAnim::Sub78_CDSObjectAdjust_thunk(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0040b880 END

// !FUNC 0x0040eaa0 BEGIN
/* 40EAA0-40EB29 00089 */
CDSAnim* CBulAnim::CreateCBulAnim() {
    return new CBulAnim;
}
// !FUNC 0x0040eaa0 END

// !FUNC 0x00439550 BEGIN
/* 439550-439558 00008 */
uchar CBulAnim::Sub78ChainOp_thunk(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00439550 END

