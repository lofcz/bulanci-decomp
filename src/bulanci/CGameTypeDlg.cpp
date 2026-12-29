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

void CGameTypeDlg::UpdateAcceptButton() {
    if (CanLoseFocus(CDSEventRecord::Accept))
        accept->CDSView_EnableWidget();
    else
        accept->CDSView_DisableWidget();
}

void CGameTypeDlg::CDSApp_BroadcastSyntheticEventToChildren(ushort message, uint sender, uint data) {
    switch (message) {
    case GameEvent::RadioChanged: {
        CRadio* changed = static_cast<CRadio*>(EventSender(sender));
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

ClassRegEntry* CGameTypeDlg::GetObjectClassTable() {
    return &gameTypeDialogClass;
}

void* __cdecl CGameTypeDlg::CreateObject() {
    return new CGameTypeDlg;
}

CGameTypeDlg::CGameTypeDlg(const CGame* game)
    : CWindow(ViewRect(0, 0, 320, 218), true) {
    EnableOptions(CenterHorizontally | CenterVertically | ValidateOnExit);
    AddChild(new CStaticText(CDSImage::Point(20, 20), gameTexts[GameText::GameTypeLabel], 2, CStaticText::ButtonFont));
    gameType = new CRadio(CDSImage::Point(40, 45));
    gameType->AddOption(gameTexts[GameText::HitMode], 0);
    gameType->AddOption(gameTexts[GameText::TimeMode], 0);
    gameType->AddOption(gameTexts[GameText::LivesMode], 0);
    AddChild(gameType);
    CStaticText* weaponLabel =
        new CStaticText(CDSImage::Point(155, 20), gameTexts[GameText::WeaponMode], 2, CStaticText::ButtonFont);
    AddChild(weaponLabel);
    weaponMode = new CRadio(CDSImage::Point(175, 45));
    weaponMode->AddOption(gameTexts[GameText::ShotgunOnly], 0);
    weaponMode->AddOption(gameTexts[GameText::AllWeapons], 0);
    AddChild(weaponMode);
    if (!game->SupportsWeaponMode()) {
        weaponLabel->CDSView_DisableWidget();
        weaponMode->CDSView_DisableWidget();
    }
    weaponMode->Hide();
    weaponLabel->Hide();
    AddChild(limitLabels[CBulanciConfigStore::ScoreLimit] =
        new CStaticText(CDSImage::Point(20, 118), gameTexts[GameText::HitLimit], 1, CStaticText::ButtonFont));
    AddChild(limits[CBulanciConfigStore::ScoreLimit] =
        new CNumEdit(ViewRect(230, 115, 288, 168), 3, 5, 999, 1));
    AddChild(limitLabels[CBulanciConfigStore::TimeLimit] =
        new CStaticText(CDSImage::Point(20, 118), gameTexts[GameText::TimeLimit], 1, CStaticText::ButtonFont));
    AddChild(limits[CBulanciConfigStore::TimeLimit] =
        new CNumEdit(ViewRect(230, 115, 288, 168), 4, 10, 9999, 1));
    AddChild(limitLabels[CBulanciConfigStore::DeathLimit] =
        new CStaticText(CDSImage::Point(20, 118), gameTexts[GameText::LifeLimit], 1, CStaticText::ButtonFont));
    AddChild(limits[CBulanciConfigStore::DeathLimit] =
        new CNumEdit(ViewRect(230, 115, 288, 168), 3, 5, 999, 1));
    AddChild(accept = new CButton(CDSImage::Point(55, 168), gameTexts[GameText::Ok],
                                CDSEventRecord::Accept, true, CDSAudioBank::IconClickSample, NULL));
    AddChild(new CButton(CDSImage::Point(180, 168), gameTexts[GameText::Cancel],
                       CDSEventRecord::Cancel, false, CDSAudioBank::IconClickSample, NULL));
}

ClassRegEntry gameTypeDialogClass(CGameTypeDlg::ClassId, &windowClass, CGameTypeDlg::CreateObject);
