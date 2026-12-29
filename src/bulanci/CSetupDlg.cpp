#include "CSetupDlg.h"
#include "CButton.h"
#include "CVolume.h"
#include "CDSAudioPlayer.h"
#include "CStaticText.h"
#include "CDsString.h"
#include "CDSClassRegistry.h"
#include "CDSStaticTexts.h"

static uint volumeImages[9] = {
    0x10072, 0x10071, 0x10073,
    0x10083, 0x10081, 0x10085,
    0x1007e, 0x1007d, 0x1007f
};

// !FUNC 0x0047b950 BEGIN
ClassRegEntry setupDlgClass(0x80a, &DAT_004b335c, CSetupDlg::CreateObject);
// !FUNC 0x0047b950 END

// !FUNC 0x0047e160 BEGIN
// VC8 generates the cleanup for setupDlgClass.
// !FUNC 0x0047e160 END

// !FUNC 0x0040e290 BEGIN
/* 40E290-40E4C8 00238 */
CSetupDlg::CSetupDlg() : CWindow(ViewRect(0, 0, 290, 140), true) {
    volumeLabel = new CStaticText(CDSImage::Point(25, 20), gameTexts[92], 1, 0x100ae);
    CDSView_AddChild(volumeLabel, 0);
    volumeBar = new CVolume(ViewRect(25, 42, 270, 80), volumeImages);
    CDSView_AddChild(volumeBar, 0);
    volumeBar->CScrollBar_SetScrollRange(-50, 50);
    CDSView_AddChild(new CButton(CDSImage::Point(55, bounds.bottom - 50), gameTexts[29], 0x8002, true, 20, 0), 0);
    CDSView_AddChild(new CButton(CDSImage::Point(155, bounds.bottom - 50), gameTexts[30], 0x8003, false, 20, 0), 0);
}
// !FUNC 0x0040e290 END

// !FUNC 0x0040e4d0 BEGIN
/* 40E4D0-40E4D6 00006 */
ClassRegEntry* CSetupDlg::GetObjectClassTable() {
    return &setupDlgClass;
}
// !FUNC 0x0040e4d0 END

// !FUNC 0x0040e4e0 BEGIN
/* 40E4E0-40E586 000A6 */
void CSetupDlg::UpdateVolumeLabel(int volume) {
    CDsString label;
    const wchar_t* format = gameTexts[92];
    label.Format(format, 50 - volume, 50 + volume);
    volumeLabel->SetLabel(label);
}
// !FUNC 0x0040e4e0 END

// !FUNC 0x0040e5b0 BEGIN
/* 40E5B0-40E5E1 00031 */
void CSetupDlg::OnEvent(ushort message, uint first, uint) {
    if (message == 7 && reinterpret_cast<CScrollBar*>(first) == volumeBar) {
        int position = volumeBar->Value();
        CDSAudioPlayer::SetPanPreview(position);
        UpdateVolumeLabel(position);
    }
}
// !FUNC 0x0040e5b0 END

// !FUNC 0x0040e590 BEGIN
/* 40E590-40E5AE 0001E */
void CSetupDlg::SetVolumeBinding(int volume) {
    volumeBar->CScrollBar_SetValue(volume);
    UpdateVolumeLabel(volume);
}
// !FUNC 0x0040e590 END

// !FUNC 0x0040f1e0 BEGIN
/* 40F1E0-40F244 00064 */
void* __cdecl CSetupDlg::CreateObject() {
    return new CSetupDlg;
}
// !FUNC 0x0040f1e0 END

