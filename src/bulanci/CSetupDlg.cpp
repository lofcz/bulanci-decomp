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

ClassRegEntry setupDlgClass(CSetupDlg::ClassId, &windowClass, CSetupDlg::CreateObject);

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

ClassRegEntry* CSetupDlg::GetObjectClassTable() {
    return &setupDlgClass;
}

void CSetupDlg::UpdateVolumeLabel(int balance) {
    CDsString label;
    const wchar_t* format = gameTexts[GameText::VolumeBalance];
    label.Format(format, Midpoint - balance, Midpoint + balance);
    balanceLabel->SetLabel(label);
}

void CSetupDlg::OnEvent(ushort message, uint first, uint) {
    if (message == CDSEventRecord::ScrollChanged && reinterpret_cast<CVolume*>(first) == balanceBar) {
        int balance = balanceBar->Value();
        CDSAudioPlayer::SetPanPreview(balance);
        UpdateVolumeLabel(balance);
    }
}

void CSetupDlg::SetVolumeBinding(int balance) {
    balanceBar->CScrollBar_SetValue(balance);
    UpdateVolumeLabel(balance);
}

void* __cdecl CSetupDlg::CreateObject() {
    return new CSetupDlg;
}
