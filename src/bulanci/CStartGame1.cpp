#include "CStartGame1.h"
#include "CGame.h"
#include "CButton.h"
#include "CStaticText.h"
#include "GameEvent.h"
#include "CBulanci.h"
#include "CDSClassRegistry.h"
#include "CDSStaticTexts.h"

// !FUNC 0x0047b5f0 BEGIN
ClassRegEntry startGame1Class(CStartGame1::ClassId, &windowClass, CStartGame1::CreateObject);
// !FUNC 0x0047b5f0 END

// !FUNC 0x0047e040 BEGIN
// !FUNC 0x0047e040 END

// !FUNC 0x0047b620 BEGIN
CDSInterfaceLink startGame1Updated(&startGame1Class, &updatedInterface,
    CastClassInterface<CStartGame1, IDSUpdated>);
// !FUNC 0x0047b620 END

// !FUNC 0x0047e050 BEGIN
// !FUNC 0x0047e050 END

// !FUNC 0x0040a830 BEGIN
// !FUNC 0x0040a830 END

// !FUNC 0x0040a860 BEGIN
void CStartGame1::CStartGame1_ApplyHostJoinVisibility() {
    if (totalPlayers->GetSelected() == OnePlayer && sessionMode->GetSelected() == CreateGame) {
        connectionType->Hide();
        connectionHeader->Hide();
    } else if (totalPlayers->GetSelected() > localPlayers->GetSelected() ||
               sessionMode->GetSelected() == JoinGame) {
        connectionType->Show();
        connectionHeader->Show();
    } else {
        connectionType->Hide();
        connectionHeader->Hide();
    }
}
// !FUNC 0x0040a860 END

// !FUNC 0x0040a970 BEGIN
void CStartGame1::CStartGame1_ApplyJoinModeVisibility(uchar mode) {
    if (mode == CreateGame) {
        totalPlayers->Show();
        totalPlayersHeader->Show();
    } else {
        totalPlayersHeader->Hide();
        totalPlayers->Hide();
    }
    ApplyLocalPlayersConstraints();
    CStartGame1_ApplyHostJoinVisibility();
}
// !FUNC 0x0040a970 END

// !FUNC 0x0040ae00 BEGIN
void CStartGame1::OnTimer(uint) {
    if (startPrompt) {
        if (startPrompt->IsVisible())
            startPrompt->Hide();
        else if (modalView == parent)
            startPrompt->Show();
    }
}
// !FUNC 0x0040ae00 END

// !FUNC 0x0040ae30 BEGIN
void CStartGame1::CDSApp_BroadcastSyntheticEventToChildren(ushort message, uint first, uint second) {
    if (message == GameEvent::RadioChanged) {
        CRadio* sender = reinterpret_cast<CRadio*>(first);
        if (sender == sessionMode)
            CStartGame1_ApplyJoinModeVisibility(sessionMode->GetSelected());
        else if (sender == totalPlayers)
            OnTotalPlayersChange(totalPlayers->GetSelected());
        else if (sender == localPlayers)
            OnLocalPlayersChange(localPlayers->GetSelected());
    } else {
        CDSView::CDSApp_BroadcastSyntheticEventToChildren(message, first, second);
    }
}
// !FUNC 0x0040ae30 END

// !FUNC 0x0040ae90 BEGIN
void CStartGame1::CDSApp_RouteSyntheticCloseEvent(ushort message, uint first, uint second) {
    if (message == GameEvent::OpenSession)
        PostEventIfPresent(parent, CDSEventRecord::Command, GameEvent::OpenSession, 0, 0);
    else
        CDSView::CDSApp_RouteSyntheticCloseEvent(message, first, second);
}
// !FUNC 0x0040ae90 END

// !FUNC 0x0040c650 BEGIN
void CStartGame1::CStartGame1_BuildUi(bool redraw) {
    typedef CDSImage::Point Point;
    ClearAllChildren();
    AddChild(new CStaticText(Point(20, 20), gameTexts[GameText::GameLabel], 2, CStaticText::ButtonFont));
    sessionMode = new CRadio(Point(30, 45));
    sessionMode->AddOption(gameTexts[GameText::CreateGame], 0);
    sessionMode->AddOption(gameTexts[GameText::JoinGame], 0);
    AddChild(sessionMode);

    totalPlayersHeader = new CStaticText(Point(20, 105), gameTexts[GameText::TotalPlayers], 2, CStaticText::ButtonFont);
    AddChild(totalPlayersHeader);
    totalPlayers = new CRadio(Point(30, 130));
    totalPlayers->AddOption(gameTexts[GameText::Training], 0);
    totalPlayers->AddOption(gameTexts[GameText::TwoPlayers], 0);
    totalPlayers->AddOption(gameTexts[GameText::ThreePlayers], 0);
    totalPlayers->AddOption(gameTexts[GameText::FourPlayers], 0);
    AddChild(totalPlayers);

    localPlayersHeader = new CStaticText(Point(20, 223), gameTexts[GameText::LocalPlayers], 2, CStaticText::ButtonFont);
    AddChild(localPlayersHeader);
    localPlayers = new CRadio(Point(30, 248));
    localPlayers->AddOption(gameTexts[GameText::OnePlayer], 0);
    localPlayers->AddOption(gameTexts[GameText::TwoPlayers], 0);
    localPlayers->AddOption(gameTexts[GameText::ThreePlayers], 0);
    AddChild(localPlayers);

    connectionHeader = new CStaticText(Point(20, 325), gameTexts[GameText::ConnectionType], 2, CStaticText::ButtonFont);
    AddChild(connectionHeader);
    connectionType = new CRadio(Point(30, 350));
    connectionType->AddOption(gameTexts[GameText::TcpIp], 0);
    connectionType->AddOption(gameTexts[GameText::Ipx], 0);
    AddChild(connectionType);
    AddChild(new CButton(Point(20, 456), gameTexts[GameText::Next], GameEvent::OpenSession,
                         true, CDSAudioBank::IconClickSample, NULL));

    startPrompt = NULL;
    CGame* game = CBulanci::GetCurrentGame();
    LoadViewData(game->LobbySettings());
    if (redraw)
        Invalidate(0, false);
}
// !FUNC 0x0040c650 END

// !FUNC 0x0040f4b0 BEGIN
ClassRegEntry* CStartGame1::GetObjectClassTable() {
    return &startGame1Class;
}
// !FUNC 0x0040f4b0 END

// !FUNC 0x0040f4c0 BEGIN
// !FUNC 0x0040f4c0 END

// !FUNC 0x0040f4d0 BEGIN
// !FUNC 0x0040f4d0 END

// !FUNC 0x0040f4e0 BEGIN
// !FUNC 0x0040f4e0 END

// !FUNC 0x0040f4f0 BEGIN
// !FUNC 0x0040f4f0 END

// !FUNC 0x0040f500 BEGIN
// !FUNC 0x0040f500 END

// !FUNC 0x0040f560 BEGIN
// !FUNC 0x0040f560 END

// !FUNC 0x0040a8c0 BEGIN
void CStartGame1::ApplyLocalPlayersConstraints() {
    if (totalPlayers->GetSelected() == OnePlayer && sessionMode->GetSelected() == CreateGame) {
        localPlayers->SetSelected(OnePlayer);
        localPlayers->Hide();
        localPlayersHeader->Hide();
    } else {
        localPlayers->Show();
        localPlayersHeader->Show();
        bool hostingPair = totalPlayers->GetSelected() == TwoPlayers &&
                           sessionMode->GetSelected() == CreateGame;
        localPlayers->SetItemEnabled(ThreePlayers, !hostingPair);
        if (localPlayers->GetSelected() == ThreePlayers && hostingPair)
            localPlayers->SetSelected(TwoPlayers);
    }
}
// !FUNC 0x0040a8c0 END

// !FUNC 0x0040a9d0 BEGIN
void CStartGame1::OnTotalPlayersChange(uchar) {
    ApplyLocalPlayersConstraints();
    CStartGame1_ApplyHostJoinVisibility();
}
// !FUNC 0x0040a9d0 END

// !FUNC 0x0040a9f0 BEGIN
void CStartGame1::OnLocalPlayersChange(uchar) {
    CStartGame1_ApplyHostJoinVisibility();
}
// !FUNC 0x0040a9f0 END

// !FUNC 0x0040fb90 BEGIN
void* CStartGame1::CreateObject() {
    return new CStartGame1;
}
// !FUNC 0x0040fb90 END
