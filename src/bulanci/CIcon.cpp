#include "CIcon.h"
#include "_Globals.h"

// !FUNC 0x00403070 BEGIN
void CIcon::CDSView_OnLButtonDownAcquireFocus(int, int buttons) {
    if (static_cast<ushort>(buttons) == 1) {
        down = true;
        ClaimModalFocusOnPress();
        Invalidate(0, false);
    }
}
// !FUNC 0x00403070 END

// !FUNC 0x004030a0 BEGIN
void CIcon::OnMouseEnter(const int*) {
    Invalidate(0, false);
}

void CIcon::OnMouseLeave(const int*) {
    Invalidate(0, false);
}
// !FUNC 0x004030a0 END

// !FUNC 0x00403e40 BEGIN
/* 403E40-403E96 00056 */
void CIcon::CIcon_Render(uchar param_1) { STUB_BODY(); }
// !FUNC 0x00403e40 END

// !FUNC 0x00403ea0 BEGIN
void CIcon::OnMouseUp(const int* point, ushort buttons) {
    if ((buttons & 1) && down) {
        down = false;
        CDSView_OnMouseUpModalInputRefresh();
        Invalidate(0, false);
        if (HitTest(point)) {
            _Globals::CDSAudioPlayer_PlayAndRelease(_Globals::TriggerBankSample(1, 0, 20, 0, 0, true), false);
            _Globals::CDSView_PostMessage_NullSafe(static_cast<IDSEventHandler*>(parent), 0x100, command, 0, 0);
        }
    }
}
// !FUNC 0x00403ea0 END

// !FUNC 0x004049e0 BEGIN
/* 4049E0-404A5A 0007A */
void* CIcon::CIcon_ctor(void* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x004049e0 END

// !FUNC 0x00404a60 BEGIN
/* 404A60-404A66 00006 */
uchar* CIcon::CIcon_GetTypeDescriptor() {
    return reinterpret_cast<uchar*>(&DAT_004b343c);
}
// !FUNC 0x00404a60 END

// !FUNC 0x00404a70 BEGIN
/* 404A70-404A78 00008 */
uchar CIcon::CIcon_AdjustorThunk04_Dtor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00404a70 END

// !FUNC 0x00404a80 BEGIN
/* 404A80-404A88 00008 */
uchar CIcon::CIcon_AdjustorThunk10_Dtor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00404a80 END

// !FUNC 0x00404a90 BEGIN
/* 404A90-404A98 00008 */
uchar CIcon::CIcon_AdjustorThunk18_Dtor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00404a90 END

// !FUNC 0x00404aa0 BEGIN
/* 404AA0-404B02 00062 */
void CIcon::CIcon_dtor(void* param_1) { STUB_BODY(); }
// !FUNC 0x00404aa0 END

// !FUNC 0x004065e0 BEGIN
/* 4065E0-4065FE 0001E */
void* CIcon::CIcon_vDtor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x004065e0 END

// !FUNC 0x004086e0 BEGIN
/* 4086E0-4087EA 0010A */
void* CIcon::CIcon_BuildAt(int param_1, int param_2, ushort param_3, int param_4) { STUB_BODY(); return 0; }
// !FUNC 0x004086e0 END

