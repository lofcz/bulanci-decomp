#include "CGameTypeDlg.h"
#include "DialogLayout.h"
#include "GameResource.h"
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
        accept->Enable();
    else
        accept->Disable();
}

void CGameTypeDlg::OnBroadcast(ushort message, uint sender, uint data) {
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
    CDSView::OnBroadcast(message, sender, data);
}

ClassRegEntry* CGameTypeDlg::GetObjectClassTable() {
    return &classInfo;
}

void* __cdecl CGameTypeDlg::CreateObject() {
    return new CGameTypeDlg;
}

CGameTypeDlg::CGameTypeDlg(const CGame* game) : CWindow(ViewRect(0, 0, 320, DialogHeight), true) {
    using namespace DialogLayout;
    typedef CDSImage::Point Point;
    enum { CountDigits = 3, MinCount = 5, MaxCount = 999 };
    enum { TimeDigits = 4, MinSeconds = 10, MaxSeconds = 9999 };
    const int optionTop = Margin + OptionsOffset;
    const int optionIndent = 20;
    const int weaponColumn = 155;
    const int buttonTop = DialogHeight - ButtonRowHeight;
    EnableOptions(CenterHorizontally | CenterVertically | ValidateOnExit);
    AddChild(new CStaticText(
        Point(Margin, Margin), gameTexts[GameText::GameTypeLabel], 2, GameResource::ButtonFont));
    gameType = new CRadio(Point(Margin + optionIndent, optionTop));
    gameType->AddOption(gameTexts[GameText::HitMode], 0);
    gameType->AddOption(gameTexts[GameText::TimeMode], 0);
    gameType->AddOption(gameTexts[GameText::LivesMode], 0);
    AddChild(gameType);
    CStaticText* weaponLabel = new CStaticText(
        Point(weaponColumn, Margin), gameTexts[GameText::WeaponMode], 2, GameResource::ButtonFont);
    AddChild(weaponLabel);
    weaponMode = new CRadio(Point(weaponColumn + optionIndent, optionTop));
    weaponMode->AddOption(gameTexts[GameText::ShotgunOnly], 0);
    weaponMode->AddOption(gameTexts[GameText::AllWeapons], 0);
    AddChild(weaponMode);
    if (!game->SupportsWeaponMode()) {
        weaponLabel->Disable();
        weaponMode->Disable();
    }
    weaponMode->Hide();
    weaponLabel->Hide();

    const Point labelPosition(Margin, 118);
    const ViewRect limitArea(230, 115, 288, buttonTop);
    AddChild(limitLabels[CBulanciConfigStore::ScoreLimit] =
                 new CStaticText(labelPosition, gameTexts[GameText::HitLimit], 1, GameResource::ButtonFont));
    AddChild(limits[CBulanciConfigStore::ScoreLimit] =
                 new CNumEdit(limitArea, CountDigits, MinCount, MaxCount, 1));
    AddChild(limitLabels[CBulanciConfigStore::TimeLimit] =
                 new CStaticText(labelPosition, gameTexts[GameText::TimeLimit], 1, GameResource::ButtonFont));
    AddChild(limits[CBulanciConfigStore::TimeLimit] =
                 new CNumEdit(limitArea, TimeDigits, MinSeconds, MaxSeconds, 1));
    AddChild(limitLabels[CBulanciConfigStore::DeathLimit] =
                 new CStaticText(labelPosition, gameTexts[GameText::LifeLimit], 1, GameResource::ButtonFont));
    AddChild(limits[CBulanciConfigStore::DeathLimit] =
                 new CNumEdit(limitArea, CountDigits, MinCount, MaxCount, 1));

    AddChild(accept = new CButton(Point(55, buttonTop), gameTexts[GameText::Ok], CDSEventRecord::Accept, true,
                                  CDSAudioBank::IconClickSample, NULL));
    AddChild(new CButton(Point(180, buttonTop), gameTexts[GameText::Cancel], CDSEventRecord::Cancel, false,
                         CDSAudioBank::IconClickSample, NULL));
}

ClassRegEntry CGameTypeDlg::classInfo(ClassId, &CWindow::classInfo, CreateObject);
