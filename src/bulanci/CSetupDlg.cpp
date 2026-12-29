#include "CSetupDlg.h"
#include "CScrollBar.h"
#include "CStaticText.h"
#include "CDsString.h"

// !FUNC 0x0040e290 BEGIN
/* 40E290-40E4C8 00238 */
void* CSetupDlg::CSetupDlgCtor(void* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0040e290 END

// !FUNC 0x0040e4d0 BEGIN
/* 40E4D0-40E4D6 00006 */
uchar* CSetupDlg::CSetupDlg_GetClassTable() {
    return reinterpret_cast<uchar*>(&DAT_004b3690);
}
// !FUNC 0x0040e4d0 END

// !FUNC 0x0040e4e0 BEGIN
/* 40E4E0-40E586 000A6 */
void CSetupDlg::UpdateVolumeLabel(int volume) {
    CDsString label;
    const wchar_t** texts = *reinterpret_cast<const wchar_t***>(&PTR_PTR_004afbbc);
    const wchar_t* format = texts[92];
    label.Format(format, 50 - volume, 50 + volume);
    volumeLabel->SetLabel(label);
}
// !FUNC 0x0040e4e0 END

// !FUNC 0x0040e5b0 BEGIN
/* 40E5B0-40E5E1 00031 */
void CSetupDlg::CSetupDlg_OnVolumeFocus(short param_1, int param_2) { STUB_BODY(); }
// !FUNC 0x0040e5b0 END

// !FUNC 0x0040e590 BEGIN
/* 40E590-40E5AE 0001E */
void CSetupDlg::SetVolumeBinding(int volume) {
    volumeBar->CScrollBar_SetValue(volume);
    UpdateVolumeLabel(volume);
}
// !FUNC 0x0040e590 END

