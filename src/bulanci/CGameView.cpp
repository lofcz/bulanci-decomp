#include "CGameView.h"
#include "CGaming.h"

// !FUNC 0x004165b0 BEGIN
/* 4165B0-4165C7 00017 */
void CGameView::PostDetach() {
    PostEvent(0x200, 0xf9, 0, 0);
}
// !FUNC 0x004165b0 END

// !FUNC 0x00418fe0 BEGIN
/* 418FE0-419009 00029 */
void CGameView::SetDepthOffset(int offset) {
    depthOffset = offset;
    state68 = 1;
    if (gaming && parent)
        gaming->InsertEntityByDepth(this);
}
// !FUNC 0x00418fe0 END

// !FUNC 0x00416f30 BEGIN
/* 416F30-416F36 00006 */
uchar* CGameView::CGameView_GetClassTable() {
    return reinterpret_cast<uchar*>(&DAT_004b3804);
}
// !FUNC 0x00416f30 END

// !FUNC 0x00416f50 BEGIN
/* 416F50-416F57 00007 */
int CGameView::GetSpatialBucketKey() const {
    return depthOffset + bounds.bottom;
}
// !FUNC 0x00416f50 END

// !FUNC 0x00417210 BEGIN
/* 417210-417256 00046 */
RECT* CGameView::GetWorldCollisionRect(RECT* result) const {
    if (viewFlags & 1) {
        *result = collision;
        result->left += bounds.left;
        result->top += bounds.top;
        result->right += bounds.left;
        result->bottom += bounds.top;
    } else {
        // A hidden view signals an empty rectangle by collapsing its width.
        result->right = result->left;
    }
    return result;
}
// !FUNC 0x00417210 END

// !FUNC 0x00418290 BEGIN
/* 418290-4182C9 00039 */
uchar CGameView::CLevelScript_FireOnSlotPlaced_FromView(uchar param_1, uchar param_2, uchar param_3) { STUB_BODY(); return 0; }
// !FUNC 0x00418290 END

// !FUNC 0x004182d0 BEGIN
/* 4182D0-4182FD 0002D */
uchar CGameView::CGameView_FireOnSlotDisplaced(uchar param_1, uchar param_2) { STUB_BODY(); return 0; }
// !FUNC 0x004182d0 END

// !FUNC 0x00418c60 BEGIN
/* 418C60-418D00 000A0 */
void* CGameView::CGameView_CreateObject() { STUB_BODY(); return 0; }
// !FUNC 0x00418c60 END


// !FUNC 0x00419010 BEGIN
/* 419010-419066 00056 */
void CGameView::CGameView_Update(int* param_1) { STUB_BODY(); }
// !FUNC 0x00419010 END

// !FUNC 0x004191a0 BEGIN
/* 4191A0-419273 000D3 */
void* CGameView::CGameView_ctor(int param_1, int param_2, int* param_3) { STUB_BODY(); return 0; }
// !FUNC 0x004191a0 END

// !FUNC 0x0041acf0 BEGIN
/* 41ACF0-41AD7D 0008D */
void CGameView::CGameView_OnEvent(short param_1, uint param_2, uint* param_3) { STUB_BODY(); }
// !FUNC 0x0041acf0 END


// !FUNC 0x00416590 BEGIN
/* 416590-4165A6 00016 */
void CGameView::CGameView_InitGamingFields() {
    state68 = 0;
    active = 0;
    state6A = 0;
    slot = 0xff;
    gaming = 0;
}
// !FUNC 0x00416590 END

// !FUNC 0x00419070 BEGIN
/* 419070-419115 000A5 */
CAnim* CGameView::CBitmap_ViewHeader_Init(CAnim* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00419070 END

// !FUNC 0x00419130 BEGIN
/* 419130-41913B 0000B */
void CGameView::CBitmap_OnDraw() { STUB_BODY(); }
// !FUNC 0x00419130 END

// !FUNC 0x00419280 BEGIN
/* 419280-4192AD 0002D */
void CGameView::CBitmap_FireOnBitmapEvtFromView(uint param_1, ushort param_2) { STUB_BODY(); }
// !FUNC 0x00419280 END

