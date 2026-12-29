#include "CBulPicture.h"
#include "_Globals.h"

// !FUNC 0x0040aa70 BEGIN
/* 40AA70-40AA96 00026 */
void CBulPicture::CBulPicture_ApplyTeamPalette(uchar color) {
    _Globals::CGame_BuildTeamPaletteLut(palette, color);
    viewVtable()->invalidate(this, 0, false);
}
// !FUNC 0x0040aa70 END

// !FUNC 0x0040aaa0 BEGIN
/* 40AAA0-40AACB 0002B */
uchar CBulPicture::CBulPicture_OnRecolorEvent(short param_1, uint param_2) { STUB_BODY(); return 0; }
// !FUNC 0x0040aaa0 END

// !FUNC 0x0040b050 BEGIN
/* 40B050-40B0B5 00065 */
uchar CBulPicture::CBulPicture_DrawSurface(void* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0040b050 END

// !FUNC 0x0040b8b0 BEGIN
/* 40B8B0-40B8B6 00006 */
uchar* CBulPicture::CBulPicture_GetClassTable() {
    return reinterpret_cast<uchar*>(&DAT_004b358c);
}
// !FUNC 0x0040b8b0 END

// !FUNC 0x0040b8c0 BEGIN
/* 40B8C0-40B8C8 00008 */
uchar CBulPicture::CBulPicture_ScalarDeletingDtor_thunk_Sub18(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0040b8c0 END

// !FUNC 0x0040b8d0 BEGIN
/* 40B8D0-40B8D8 00008 */
uchar CBulPicture::CBulPicture_ScalarDeletingDtor_thunk_Sub4(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0040b8d0 END

// !FUNC 0x0040b8e0 BEGIN
/* 40B8E0-40B8E8 00008 */
uchar CBulPicture::CBulPicture_ScalarDeletingDtor_thunk_Sub10(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0040b8e0 END

// !FUNC 0x0040b8f0 BEGIN
/* 40B8F0-40B94E 0005E */
void CBulPicture::CBulPicture_dtor(uchar param_1) { STUB_BODY(); }
// !FUNC 0x0040b8f0 END

// !FUNC 0x0040eb30 BEGIN
/* 40EB30-40EBCA 0009A */
void* CBulPicture::CBulPicture_Create() { STUB_BODY(); return 0; }
// !FUNC 0x0040eb30 END

// !FUNC 0x0040ebd0 BEGIN
/* 40EBD0-40EBEE 0001E */
void* CBulPicture::CBulPicture_ScalarDeletingDtor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0040ebd0 END

// !FUNC 0x004101d0 BEGIN
/* 4101D0-4102C9 000F9 */
void* CBulPicture::CBulPicture_ctor(int param_1, int param_2, uint param_3, uint param_4) { STUB_BODY(); return 0; }
// !FUNC 0x004101d0 END

