#include "CStartGame1.h"
#include "_Globals.h"

// !FUNC 0x00401280 BEGIN
/* 401280-40128B 0000B */
CGame* __stdcall CStartGame1::CStartGame1_GetEmbeddedCGamePtr() {
    // The application destructor destroys its embedded game at 0x40295c.
    return reinterpret_cast<CGame*>(reinterpret_cast<uchar*>(DAT_004b3b88) + 0x284);
}
// !FUNC 0x00401280 END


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
uchar CStartGame1::CStartGame1_BuildUi(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0040c650 END

// !FUNC 0x0040f400 BEGIN
/* 40F400-40F4AB 000AB */
void* CStartGame1::CStartGame1_ctor(void* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0040f400 END

// !FUNC 0x0040f4b0 BEGIN
/* 40F4B0-40F4B6 00006 */
char** CStartGame1::GetObjectClassTable() {
    return reinterpret_cast<char**>(&DAT_004b3538);
}
// !FUNC 0x0040f4b0 END

// !FUNC 0x0040f4c0 BEGIN
/* 40F4C0-40F4C8 00008 */
uchar CStartGame1::CStartGame1_ScalarDeletingDtor_thunk_Sub10(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0040f4c0 END

// !FUNC 0x0040f4d0 BEGIN
/* 40F4D0-40F4D8 00008 */
uchar CStartGame1::CStartGame1_ScalarDeletingDtor_thunk_Sub70(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0040f4d0 END

// !FUNC 0x0040f4e0 BEGIN
/* 40F4E0-40F4E8 00008 */
uchar CStartGame1::CStartGame1_ScalarDeletingDtor_thunk_Sub18(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0040f4e0 END

// !FUNC 0x0040f4f0 BEGIN
/* 40F4F0-40F4F8 00008 */
uchar CStartGame1::CStartGame1_AdjustOffsetDtor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0040f4f0 END

// !FUNC 0x0040f500 BEGIN
/* 40F500-40F55A 0005A */
uchar CStartGame1::CStartGame1_dtor(int param_1, uint param_2) { STUB_BODY(); return 0; }
// !FUNC 0x0040f500 END

// !FUNC 0x0040f560 BEGIN
/* 40F560-40F57E 0001E */
void* CStartGame1::CStartGame1_ScalarDeletingDtor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0040f560 END

// !FUNC 0x0040a8c0 BEGIN
/* 40A8C0-40A961 000A1 */
void CStartGame1::ApplyLocalPlayersConstraints()
{
    if (!totalPlayers->GetSelected() && !gameType->GetSelected()) {
        localPlayers->CRadio_SetSelected(0);
        localPlayers->Hide();
        localPlayersHeader->Hide();
    } else {
        localPlayers->Show();
        localPlayersHeader->Show();
        bool restricted = totalPlayers->GetSelected() == 1 && !gameType->GetSelected();
        localPlayers->SetItemDisabled(2, !restricted);
        if (localPlayers->GetSelected() == 2 && restricted)
            localPlayers->CRadio_SetSelected(1);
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

