#include "CGameTypeDlg.h"
#include "CDSClassRegistry.h"
#include "CDSAudioBank.h"
#include "GameEvent.h"
#include "CDsString.h"
#include "CGame.h"
#include "CButton.h"
#include "CRadio.h"
#include "CStaticText.h"
#include "CDSStaticTexts.h"
#include "CNumEdit.h"

// !FUNC 0x0040aad0 BEGIN
void CGameTypeDlg::UpdateAcceptButton() {
    if (CanLoseFocus(CDSEventRecord::Accept))
        accept->CDSView_EnableWidget();
    else
        accept->CDSView_DisableWidget();
}
// !FUNC 0x0040aad0 END

// !FUNC 0x0040ab00 BEGIN
void CGameTypeDlg::CDSApp_BroadcastSyntheticEventToChildren(ushort message, uint sender, uint data) {
    switch (message) {
    case GameEvent::RadioChanged: {
        CRadio* changed = reinterpret_cast<CRadio*>(sender);
        if (gameType == changed) {
            for (int i = 0; i < CBulanciConfigStore::GameTypeCount; ++i) {
                limitLabels[i]->Hide();
                limits[i]->Hide();
            }
            int selected = changed->GetSelected();
            limitLabels[selected]->Show();
            limits[selected]->Show();
            UpdateAcceptButton();
        }
        break;
    }
    case GameEvent::TextChanged:
        UpdateAcceptButton();
        break;
    }
    CDSView::CDSApp_BroadcastSyntheticEventToChildren(message, sender, data);
}
// !FUNC 0x0040ab00 END

// !FUNC 0x0040bc00 BEGIN
ClassRegEntry* CGameTypeDlg::GetObjectClassTable() {
    return &gameTypeDialogClass;
}
// !FUNC 0x0040bc00 END

// !FUNC 0x0040ee40 BEGIN
void* __cdecl CGameTypeDlg::CreateObject() {
    return new CGameTypeDlg;
}
// !FUNC 0x0040ee40 END

// !FUNC 0x0040d930 BEGIN
CGameTypeDlg::CGameTypeDlg(const CGame* game)
    : CWindow(ViewRect(0, 0, 320, 218), true) {
    EnableOptions(CenterHorizontally | CenterVertically | ValidateOnExit);
    Attach(new CStaticText(CDSImage::Point(20, 20), gameTexts[GameText::GameTypeLabel], 2, CStaticText::ButtonFont));
    gameType = new CRadio(CDSImage::Point(40, 45));
    gameType->AddOption(gameTexts[GameText::HitMode], 0);
    gameType->AddOption(gameTexts[GameText::TimeMode], 0);
    gameType->AddOption(gameTexts[GameText::LivesMode], 0);
    Attach(gameType);
    CStaticText* weaponLabel =
        new CStaticText(CDSImage::Point(155, 20), gameTexts[GameText::WeaponMode], 2, CStaticText::ButtonFont);
    Attach(weaponLabel);
    weaponMode = new CRadio(CDSImage::Point(175, 45));
    weaponMode->AddOption(gameTexts[GameText::ShotgunOnly], 0);
    weaponMode->AddOption(gameTexts[GameText::AllWeapons], 0);
    Attach(weaponMode);
    if (!game->SupportsWeaponMode()) {
        weaponLabel->CDSView_DisableWidget();
        weaponMode->CDSView_DisableWidget();
    }
    weaponMode->Hide();
    weaponLabel->Hide();
    Attach(limitLabels[CBulanciConfigStore::ScoreLimit] =
        new CStaticText(CDSImage::Point(20, 118), gameTexts[GameText::HitLimit], 1, CStaticText::ButtonFont));
    Attach(limits[CBulanciConfigStore::ScoreLimit] =
        new CNumEdit(ViewRect(230, 115, 288, 168), 3, 5, 999, 1));
    Attach(limitLabels[CBulanciConfigStore::TimeLimit] =
        new CStaticText(CDSImage::Point(20, 118), gameTexts[GameText::TimeLimit], 1, CStaticText::ButtonFont));
    Attach(limits[CBulanciConfigStore::TimeLimit] =
        new CNumEdit(ViewRect(230, 115, 288, 168), 4, 10, 9999, 1));
    Attach(limitLabels[CBulanciConfigStore::DeathLimit] =
        new CStaticText(CDSImage::Point(20, 118), gameTexts[GameText::LifeLimit], 1, CStaticText::ButtonFont));
    Attach(limits[CBulanciConfigStore::DeathLimit] =
        new CNumEdit(ViewRect(230, 115, 288, 168), 3, 5, 999, 1));
    Attach(accept = new CButton(CDSImage::Point(55, 168), gameTexts[GameText::Ok],
                                CDSEventRecord::Accept, true, CDSAudioBank::IconClickSample, NULL));
    Attach(new CButton(CDSImage::Point(180, 168), gameTexts[GameText::Cancel],
                       CDSEventRecord::Cancel, false, CDSAudioBank::IconClickSample, NULL));
}
// !FUNC 0x0040d930 END

// !FUNC 0x0047b770 BEGIN
ClassRegEntry gameTypeDialogClass(CGameTypeDlg::ClassId, &windowClass, CGameTypeDlg::CreateObject);
// !FUNC 0x0047b770 END

// !FUNC 0x0047e0c0 BEGIN
// !FUNC 0x0047e0c0 END
