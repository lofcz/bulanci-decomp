#include "CGame.h"
#include "CButton.h"
#include "CStartGame1.h"
#include "_Globals.h"
#include "CBulanci.h"
#include "CDSClassRegistry.h"

// !FUNC 0x0047b5f0 BEGIN
ClassRegEntry startGame1Class(0x7d9, reinterpret_cast<ClassRegEntry*>(&DAT_004b335c), CStartGame1::CreateObject);
// !FUNC 0x0047b5f0 END

// !FUNC 0x0047e040 BEGIN
// Compiler-generated cleanup for startGame1Class.
// !FUNC 0x0047e040 END

// !FUNC 0x0047b620 BEGIN
CDSInterfaceLink startGame1Updated(&startGame1Class, &DAT_004b7c40,
    CastClassInterface<CStartGame1, IDSUpdated>);
// !FUNC 0x0047b620 END

// !FUNC 0x0047e050 BEGIN
// Compiler-generated cleanup for startGame1Updated.
// !FUNC 0x0047e050 END

// !FUNC 0x0040a830 BEGIN
// Shared IDSUpdated adjustment for lobby windows.
// !FUNC 0x0040a830 END

// !FUNC 0x0040a860 BEGIN
/* 40A860-40A8C0 00060 */
void CStartGame1::CStartGame1_ApplyHostJoinVisibility() {
    if (!totalPlayers->GetSelected() && !gameType->GetSelected()) {
        hostJoin->Hide();
        hostHeader->Hide();
    } else if (totalPlayers->GetSelected() > localPlayers->GetSelected() || gameType->GetSelected() == 1) {
        hostJoin->Show();
        hostHeader->Show();
    } else {
        hostJoin->Hide();
        hostHeader->Hide();
    }
}
// !FUNC 0x0040a860 END


// !FUNC 0x0040a970 BEGIN
/* 40A970-40A9CA 0005A */
void CStartGame1::CStartGame1_ApplyJoinModeVisibility(uchar join) {
    if (!join) {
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
/* 40AE00-40AE2A 0002A */
void CStartGame1::OnTimer(uint) {
    if (modalChild) {
        if (modalChild->IsVisible())
            modalChild->Hide();
        else if (DAT_004b3b8c == parent)
            modalChild->Show();
    }
}
// !FUNC 0x0040ae00 END

// !FUNC 0x0040ae30 BEGIN
/* 40AE30-40AE8C 0005C */
void CStartGame1::CDSApp_BroadcastSyntheticEventToChildren(ushort message, uint first, uint second) {
    if (message == 0xce) {
        CRadio* sender = reinterpret_cast<CRadio*>(first);
        if (sender == gameType)
            CStartGame1_ApplyJoinModeVisibility(gameType->GetSelected());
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
/* 40AE90-40AECB 0003B */
void CStartGame1::CDSApp_RouteSyntheticCloseEvent(ushort message, uint first, uint second) {
    if (message == 0xcf)
        _Globals::CDSView_PostMessage_NullSafe(static_cast<IDSEventHandler*>(parent), 0x100, 0xcf, 0, 0);
    else
        CDSView::CDSApp_RouteSyntheticCloseEvent(message, first, second);
}
// !FUNC 0x0040ae90 END

// !FUNC 0x0040c650 BEGIN
/* 40C650-40CC5D 0060D */
void CStartGame1::CStartGame1_BuildUi(bool redraw) {
    typedef CDSImage::Point Point;
    ClearAllChildren();
    AddChild(new CStaticText(Point(20, 20), PTR_PTR_004afbbc[34], 2, 0x100ae));
    gameType = new CRadio(Point(30, 45));
    gameType->AddOption(PTR_PTR_004afbbc[35], 0);
    gameType->AddOption(PTR_PTR_004afbbc[36], 0);
    AddChild(gameType);

    totalPlayersHeader = new CStaticText(Point(20, 105), PTR_PTR_004afbbc[37], 2, 0x100ae);
    AddChild(totalPlayersHeader);
    totalPlayers = new CRadio(Point(30, 130));
    totalPlayers->AddOption(PTR_PTR_004afbbc[107], 0);
    totalPlayers->AddOption(PTR_PTR_004afbbc[39], 0);
    totalPlayers->AddOption(PTR_PTR_004afbbc[40], 0);
    totalPlayers->AddOption(PTR_PTR_004afbbc[41], 0);
    AddChild(totalPlayers);

    localPlayersHeader = new CStaticText(Point(20, 223), PTR_PTR_004afbbc[42], 2, 0x100ae);
    AddChild(localPlayersHeader);
    localPlayers = new CRadio(Point(30, 248));
    localPlayers->AddOption(PTR_PTR_004afbbc[38], 0);
    localPlayers->AddOption(PTR_PTR_004afbbc[39], 0);
    localPlayers->AddOption(PTR_PTR_004afbbc[40], 0);
    AddChild(localPlayers);

    hostHeader = new CStaticText(Point(20, 325), PTR_PTR_004afbbc[43], 2, 0x100ae);
    AddChild(hostHeader);
    hostJoin = new CRadio(Point(30, 350));
    hostJoin->AddOption(PTR_PTR_004afbbc[44], 0);
    hostJoin->AddOption(PTR_PTR_004afbbc[45], 0);
    AddChild(hostJoin);
    AddChild(new CButton(Point(20, 456), PTR_PTR_004afbbc[48], 0xcf, true, 20, 0));

    modalChild = 0;
    CGame* game = CBulanci::GetCurrentGame();
    LoadViewData(game->LobbySettings());
    if (redraw)
        Invalidate(0, false);
}
// !FUNC 0x0040c650 END

// !FUNC 0x0040f400 BEGIN
/* 40F400-40F4AB 000AB */
CStartGame1::CStartGame1() : CWindow(ViewRect(250, 60, 760, 560), false) {
    CStartGame1_BuildUi(false);
}
// !FUNC 0x0040f400 END

// !FUNC 0x0040f4b0 BEGIN
/* 40F4B0-40F4B6 00006 */
char** CStartGame1::GetObjectClassTable() {
    return reinterpret_cast<char**>(&startGame1Class);
}
// !FUNC 0x0040f4b0 END

// !FUNC 0x0040f4c0 BEGIN
// Generated by VC8 for the implicit virtual destructor.
// !FUNC 0x0040f4c0 END

// !FUNC 0x0040f4d0 BEGIN
// Generated by VC8 for the implicit virtual destructor.
// !FUNC 0x0040f4d0 END

// !FUNC 0x0040f4e0 BEGIN
// Generated by VC8 for the implicit virtual destructor.
// !FUNC 0x0040f4e0 END

// !FUNC 0x0040f4f0 BEGIN
// Generated by VC8 for the implicit virtual destructor.
// !FUNC 0x0040f4f0 END

// !FUNC 0x0040f500 BEGIN
// Generated by VC8 for the implicit virtual destructor.
// !FUNC 0x0040f500 END

// !FUNC 0x0040f560 BEGIN
// Generated by VC8 for the implicit virtual destructor.
// !FUNC 0x0040f560 END

// !FUNC 0x0040a8c0 BEGIN
/* 40A8C0-40A961 000A1 */
void CStartGame1::ApplyLocalPlayersConstraints()
{
    if (!totalPlayers->GetSelected() && !gameType->GetSelected()) {
        localPlayers->SetSelected(0);
        localPlayers->Hide();
        localPlayersHeader->Hide();
    } else {
        localPlayers->Show();
        localPlayersHeader->Show();
        bool restricted = totalPlayers->GetSelected() == 1 && !gameType->GetSelected();
        localPlayers->SetItemEnabled(2, !restricted);
        if (localPlayers->GetSelected() == 2 && restricted)
            localPlayers->SetSelected(1);
    }
}
// !FUNC 0x0040a8c0 END

// !FUNC 0x0040a9d0 BEGIN
/* 40A9D0-40A9E3 00013 */
void CStartGame1::OnTotalPlayersChange(uchar) {
    ApplyLocalPlayersConstraints();
    CStartGame1_ApplyHostJoinVisibility();
}
// !FUNC 0x0040a9d0 END

// !FUNC 0x0040a9f0 BEGIN
/* 40A9F0-40A9F8 00008 */
void CStartGame1::OnLocalPlayersChange(uchar) {
    CStartGame1_ApplyHostJoinVisibility();
}
// !FUNC 0x0040a9f0 END


// !FUNC 0x0040fb90 BEGIN
/* 40FB90-40FBF7 00067 */
void* CStartGame1::CreateObject() {
    return new CStartGame1;
}
// !FUNC 0x0040fb90 END
