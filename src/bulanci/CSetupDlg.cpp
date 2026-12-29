#include "CSetupDlg.h"
#include "DialogLayout.h"
#include "GameResource.h"
#include "CButton.h"
#include "CDSAudioBank.h"
#include "CDSAudioPlayer.h"
#include "CStaticText.h"
#include "CDsString.h"
#include "CDSClassRegistry.h"
#include "CDSStaticTexts.h"

static uint volumeImages[] = {
    GameResource::VolumeLeft, GameResource::VolumeLeftHover, GameResource::VolumeLeftPressed,
    GameResource::HorizontalThumb, GameResource::HorizontalThumbHover, GameResource::HorizontalThumbPressed,
    GameResource::VolumeRight, GameResource::VolumeRightHover, GameResource::VolumeRightPressed
};

ClassRegEntry CSetupDlg::classInfo(ClassId, &CWindow::classInfo, CreateObject);

CSetupDlg::CSetupDlg() : CWindow(ViewRect(0, 0, 290, 140), true) {
    using namespace DialogLayout;
    typedef CDSImage::Point Point;
    const int buttonLeft = 55;
    balanceLabel = new CStaticText(Point(25, Margin), gameTexts[GameText::VolumeBalance],
                                   1, GameResource::ButtonFont);
    AddChild(balanceLabel);
    balanceBar = new CVolume(ViewRect(25, 42, 270, 80), volumeImages);
    AddChild(balanceBar);
    balanceBar->SetRange(-Midpoint, Midpoint);
    AddChild(new CButton(Point(buttonLeft, bounds.bottom - ButtonRowHeight), gameTexts[GameText::Ok],
                         CDSEventRecord::Accept, true, CDSAudioBank::IconClickSample, NULL));
    AddChild(new CButton(Point(buttonLeft + ButtonSpacing, bounds.bottom - ButtonRowHeight),
                         gameTexts[GameText::Cancel], CDSEventRecord::Cancel,
                         false, CDSAudioBank::IconClickSample, NULL));
}

ClassRegEntry* CSetupDlg::GetObjectClassTable() {
    return &classInfo;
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
