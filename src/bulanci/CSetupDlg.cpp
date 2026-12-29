#include "CSetupDlg.h"
#include "GameResource.h"
#include "CButton.h"
#include "CDSAudioBank.h"
#include "CDSAudioPlayer.h"
#include "CStaticText.h"
#include "CDsString.h"
#include "CDSClassRegistry.h"
#include "CDSStaticTexts.h"

static const uint volumeImages[] = {
    GameResource::VolumeLeft, GameResource::VolumeLeftHover, GameResource::VolumeLeftPressed,
    GameResource::HorizontalThumb, GameResource::HorizontalThumbHover, GameResource::HorizontalThumbPressed,
    GameResource::VolumeRight, GameResource::VolumeRightHover, GameResource::VolumeRightPressed
};

ClassRegEntry setupDlgClass(CSetupDlg::ClassId, &windowClass, CSetupDlg::CreateObject);

CSetupDlg::CSetupDlg() : CWindow(ViewRect(0, 0, 290, 140), true) {
    balanceLabel = new CStaticText(CDSImage::Point(25, 20), gameTexts[GameText::VolumeBalance],
                                   1, GameResource::ButtonFont);
    AddChild(balanceLabel);
    balanceBar = new CVolume(ViewRect(25, 42, 270, 80), volumeImages);
    AddChild(balanceBar);
    balanceBar->SetRange(-Midpoint, Midpoint);
    AddChild(new CButton(CDSImage::Point(55, bounds.bottom - 50), gameTexts[GameText::Ok],
                         CDSEventRecord::Accept, true, CDSAudioBank::IconClickSample, NULL));
    AddChild(new CButton(CDSImage::Point(155, bounds.bottom - 50), gameTexts[GameText::Cancel],
                         CDSEventRecord::Cancel, false, CDSAudioBank::IconClickSample, NULL));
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
    if (message == CDSEventRecord::ScrollChanged && EventSender(first) == balanceBar) {
        int balance = balanceBar->Value();
        PreviewBalance(balance);
        UpdateVolumeLabel(balance);
    }
}

void CSetupDlg::SetVolumeBinding(int balance) {
    balanceBar->SetValue(balance);
    UpdateVolumeLabel(balance);
}

void* __cdecl CSetupDlg::CreateObject() {
    return new CSetupDlg;
}
