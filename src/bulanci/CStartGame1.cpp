#include "CStartGame1.h"
#include "GameResource.h"
#include "CGame.h"
#include "CButton.h"
#include "CStaticText.h"
#include "GameEvent.h"
#include "CBulanci.h"
#include "CDSClassRegistry.h"
#include "CDSStaticTexts.h"

ClassRegEntry CStartGame1::classInfo(ClassId, &CWindow::classInfo, CreateObject);

CDSInterfaceLink CStartGame1::updatedLink(&classInfo, &IDSUpdated::interfaceInfo,
    CastClassInterface<CStartGame1, IDSUpdated>);

void CStartGame1::UpdateConnectionVisibility() {
    if (totalPlayers->GetSelected() == OnePlayer &&
        sessionMode->GetSelected() == CBulanciConfigStore::CreateGame) {
        connectionType->Hide();
        connectionHeader->Hide();
    } else if (totalPlayers->GetSelected() > localPlayers->GetSelected() ||
               sessionMode->GetSelected() == CBulanciConfigStore::JoinGame) {
        connectionType->Show();
        connectionHeader->Show();
    } else {
        connectionType->Hide();
        connectionHeader->Hide();
    }
}

void CStartGame1::UpdateSessionMode(uchar mode) {
    if (mode == CBulanciConfigStore::CreateGame) {
        totalPlayers->Show();
        totalPlayersHeader->Show();
    } else {
        totalPlayersHeader->Hide();
        totalPlayers->Hide();
    }
    ApplyLocalPlayersConstraints();
    UpdateConnectionVisibility();
}

void CStartGame1::OnTimer(uint) {
    if (startPrompt) {
        if (startPrompt->IsVisible())
            startPrompt->Hide();
        else if (modalView == parent)
            startPrompt->Show();
    }
}

void CStartGame1::OnBroadcast(ushort message, uint first, uint second) {
    if (message == GameEvent::RadioChanged) {
        CRadio* sender = static_cast<CRadio*>(EventSender(first));
        if (sender == sessionMode)
            UpdateSessionMode(sessionMode->GetSelected());
        else if (sender == totalPlayers)
            OnTotalPlayersChange(totalPlayers->GetSelected());
        else if (sender == localPlayers)
            OnLocalPlayersChange(localPlayers->GetSelected());
    } else {
        CDSView::OnBroadcast(message, first, second);
    }
}

void CStartGame1::OnCommand(ushort message, uint first, uint second) {
    if (message == GameEvent::OpenSession)
        PostEventIfPresent(parent, CDSEventRecord::Command, GameEvent::OpenSession, 0, 0);
    else
        CDSView::OnCommand(message, first, second);
}

void CStartGame1::CreateControls(bool redraw) {
    using namespace DialogLayout;
    typedef CDSImage::Point Point;
    const int radioLeft = Margin + 10;
    int top = Margin;
    ClearAllChildren();
    AddChild(
        new CStaticText(Point(Margin, top), gameTexts[GameText::GameLabel], 2, GameResource::ButtonFont));
    sessionMode = new CRadio(Point(radioLeft, top + OptionsOffset));
    sessionMode->AddOption(gameTexts[GameText::CreateGame], 0);
    sessionMode->AddOption(gameTexts[GameText::JoinGame], 0);
    AddChild(sessionMode);

    top = 105;
    totalPlayersHeader =
        new CStaticText(Point(Margin, top), gameTexts[GameText::TotalPlayers], 2, GameResource::ButtonFont);
    AddChild(totalPlayersHeader);
    totalPlayers = new CRadio(Point(radioLeft, top + OptionsOffset));
    totalPlayers->AddOption(gameTexts[GameText::Training], 0);
    totalPlayers->AddOption(gameTexts[GameText::TwoPlayers], 0);
    totalPlayers->AddOption(gameTexts[GameText::ThreePlayers], 0);
    totalPlayers->AddOption(gameTexts[GameText::FourPlayers], 0);
    AddChild(totalPlayers);

    top = 223;
    localPlayersHeader =
        new CStaticText(Point(Margin, top), gameTexts[GameText::LocalPlayers], 2, GameResource::ButtonFont);
    AddChild(localPlayersHeader);
    localPlayers = new CRadio(Point(radioLeft, top + OptionsOffset));
    localPlayers->AddOption(gameTexts[GameText::OnePlayer], 0);
    localPlayers->AddOption(gameTexts[GameText::TwoPlayers], 0);
    localPlayers->AddOption(gameTexts[GameText::ThreePlayers], 0);
    AddChild(localPlayers);

    top = 325;
    connectionHeader =
        new CStaticText(Point(Margin, top), gameTexts[GameText::ConnectionType], 2, GameResource::ButtonFont);
    AddChild(connectionHeader);
    connectionType = new CRadio(Point(radioLeft, top + OptionsOffset));
    connectionType->AddOption(gameTexts[GameText::TcpIp], 0);
    connectionType->AddOption(gameTexts[GameText::Ipx], 0);
    AddChild(connectionType);
    AddChild(new CButton(Point(LobbyButtonX - PanelLeft, LobbyButtonY - PanelTop), gameTexts[GameText::Next],
                         GameEvent::OpenSession, true, CDSAudioBank::IconClickSample, NULL));

    startPrompt = NULL;
    CGame* game = CBulanci::GetCurrentGame();
    LoadViewData(game->LobbySettings());
    if (redraw)
        Invalidate(NULL, false);
}

ClassRegEntry* CStartGame1::GetObjectClassTable() {
    return &classInfo;
}

void CStartGame1::ApplyLocalPlayersConstraints() {
    if (totalPlayers->GetSelected() == OnePlayer &&
        sessionMode->GetSelected() == CBulanciConfigStore::CreateGame) {
        localPlayers->SetSelected(OnePlayer);
        localPlayers->Hide();
        localPlayersHeader->Hide();
    } else {
        localPlayers->Show();
        localPlayersHeader->Show();
        bool hostingPair = totalPlayers->GetSelected() == TwoPlayers &&
                           sessionMode->GetSelected() == CBulanciConfigStore::CreateGame;
        localPlayers->SetItemEnabled(ThreePlayers, !hostingPair);
        if (localPlayers->GetSelected() == ThreePlayers && hostingPair)
            localPlayers->SetSelected(TwoPlayers);
    }
}

void CStartGame1::OnTotalPlayersChange(uchar) {
    ApplyLocalPlayersConstraints();
    UpdateConnectionVisibility();
}

void CStartGame1::OnLocalPlayersChange(uchar) {
    UpdateConnectionVisibility();
}

void* CStartGame1::CreateObject() {
    return new CStartGame1;
}
