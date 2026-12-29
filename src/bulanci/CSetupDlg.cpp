#include "CSetupDlg.h"
#include "CButton.h"
#include "CDSAudioBank.h"
#include "CDSAudioPlayer.h"
#include "CStaticText.h"
#include "CDsString.h"
#include "CDSClassRegistry.h"
#include "CDSStaticTexts.h"

static const uint volumeImages[] = {
    0x10072, 0x10071, 0x10073,
    0x10083, 0x10081, 0x10085,
    0x1007e, 0x1007d, 0x1007f
};

// !FUNC 0x0047b950 BEGIN
ClassRegEntry setupDlgClass(CSetupDlg::ClassId, &windowClass, CSetupDlg::CreateObject);
// !FUNC 0x0047b950 END

// !FUNC 0x0047e160 BEGIN
// !FUNC 0x0047e160 END

// !FUNC 0x0040e290 BEGIN
CSetupDlg::CSetupDlg() : CWindow(ViewRect(0, 0, 290, 140), true) {
    balanceLabel = new CStaticText(CDSImage::Point(25, 20), gameTexts[GameText::VolumeBalance],
                                   1, CStaticText::ButtonFont);
    CDSView_AddChild(balanceLabel, 0);
    balanceBar = new CVolume(ViewRect(25, 42, 270, 80), volumeImages);
    CDSView_AddChild(balanceBar, 0);
    balanceBar->CScrollBar_SetScrollRange(-Midpoint, Midpoint);
    CDSView_AddChild(new CButton(CDSImage::Point(55, bounds.bottom - 50), gameTexts[GameText::Ok],
                                CDSEventRecord::Accept, true, CDSAudioBank::IconClickSample, NULL), 0);
    CDSView_AddChild(new CButton(CDSImage::Point(155, bounds.bottom - 50), gameTexts[GameText::Cancel],
                                CDSEventRecord::Cancel, false, CDSAudioBank::IconClickSample, NULL), 0);
}
// !FUNC 0x0040e290 END

// !FUNC 0x0040e4d0 BEGIN
ClassRegEntry* CSetupDlg::GetObjectClassTable() {
    return &setupDlgClass;
}
// !FUNC 0x0040e4d0 END

// !FUNC 0x0040e4e0 BEGIN
void CSetupDlg::UpdateVolumeLabel(int balance) {
    CDsString label;
    const wchar_t* format = gameTexts[GameText::VolumeBalance];
    label.Format(format, Midpoint - balance, Midpoint + balance);
    balanceLabel->SetLabel(label);
}
// !FUNC 0x0040e4e0 END

// !FUNC 0x0040e5b0 BEGIN
void CSetupDlg::OnEvent(ushort message, uint first, uint) {
    if (message == CDSEventRecord::ScrollChanged && reinterpret_cast<CVolume*>(first) == balanceBar) {
        int balance = balanceBar->Value();
        CDSAudioPlayer::SetPanPreview(balance);
        UpdateVolumeLabel(balance);
    }
}
// !FUNC 0x0040e5b0 END

// !FUNC 0x0040e590 BEGIN
void CSetupDlg::SetVolumeBinding(int balance) {
    balanceBar->CScrollBar_SetValue(balance);
    UpdateVolumeLabel(balance);
}
// !FUNC 0x0040e590 END

// !FUNC 0x0040f1e0 BEGIN
void* __cdecl CSetupDlg::CreateObject() {
    return new CSetupDlg;
}
// !FUNC 0x0040f1e0 END

