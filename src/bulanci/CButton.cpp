#include "CButton.h"
#include "_Globals.h"

// !FUNC 0x004030b0 BEGIN
/* 4030B0-4030DA 0002A */
void CButton::PlayClickSound() {
    if (clickSound != -1) {
        _Globals::CDSAudioPlayer_PlayAndRelease(
            _Globals::TriggerBankSample(1, 0, clickSound, 0, 0, true), false);
    }
}
// !FUNC 0x004030b0 END

// !FUNC 0x004030e0 BEGIN
/* 4030E0-40311A 0003A */
uchar CButton::CButton_OnMouseDown(uint param_1, short param_2) { STUB_BODY(); return 0; }
// !FUNC 0x004030e0 END

// !FUNC 0x00403f20 BEGIN
/* 403F20-403F8A 0006A */
uchar CButton::CButton_OnMouseUp(uint param_1, uchar param_2) { STUB_BODY(); return 0; }
// !FUNC 0x00403f20 END

// !FUNC 0x00403f90 BEGIN
/* 403F90-40402B 0009B */
uint CButton::CButton_OnKeyDown(uchar param_1, char param_2) { STUB_BODY(); return 0; }
// !FUNC 0x00403f90 END

// !FUNC 0x00404060 BEGIN
/* 404060-4040B9 00059 */
void CButton::OnFocusReceived(ushort message, uint, uint) {
    if (!pressed && message == 6 && activateOnFocus &&
        (viewFlags & (Visible | Disabled)) == Visible) {
        _Globals::CDSView_PostMessage_NullSafe(
            static_cast<IDSEventHandler*>(parent), 0x100, command, 0, 0);
        PlayClickSound();
    }
}
// !FUNC 0x00404060 END

// !FUNC 0x00404b10 BEGIN
/* 404B10-404B9C 0008C */
void* CButton::CButton_ctor(void* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00404b10 END

// !FUNC 0x00404ba0 BEGIN
/* 404BA0-404BA6 00006 */
uchar* CButton::CButton_GetTypeDescriptor() {
    return reinterpret_cast<uchar*>(&DAT_004b3370);
}
// !FUNC 0x00404ba0 END

// !FUNC 0x00404bb0 BEGIN
/* 404BB0-404BB8 00008 */
uchar CButton::CButton_AdjustorThunk04_Dtor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00404bb0 END

// !FUNC 0x00404bc0 BEGIN
/* 404BC0-404BC8 00008 */
uchar CButton::CButton_AdjustorThunk10_Dtor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00404bc0 END

// !FUNC 0x00404bd0 BEGIN
/* 404BD0-404BD8 00008 */
uchar CButton::CButton_AdjustorThunk18_Dtor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00404bd0 END

// !FUNC 0x00405600 BEGIN
/* 405600-4056A7 000A7 */
void CButton::CButton_dtor(uchar param_1) { STUB_BODY(); }
// !FUNC 0x00405600 END

// !FUNC 0x004056b0 BEGIN
/* 4056B0-4057B3 00103 */
void CButton::CButton_Render(uchar param_1) { STUB_BODY(); }
// !FUNC 0x004056b0 END

// !FUNC 0x00406670 BEGIN
/* 406670-40668E 0001E */
void* CButton::CButton_vDtor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00406670 END

// !FUNC 0x004087f0 BEGIN
/* 4087F0-4089BC 001CC */
uint* CButton::CButton_BuildAt(int param_1, ushort param_2, CBulanci param_3, uint param_4, uint param_5, uint param_6, uint* param_7) { STUB_BODY(); return 0; }
// !FUNC 0x004087f0 END

