#ifndef _C_START_GAME1
#define _C_START_GAME1

#include "CWindow.h"
#include "CDSUpdatedItem.h"
#include "CRadio.h"

class CStartGame1 : public CWindow, public IDSUpdated {
    enum SessionMode { CreateGame, JoinGame };
    enum PlayerSelection { OnePlayer, TwoPlayers, ThreePlayers, FourPlayers };

    CRadio* sessionMode;
    CRadio* totalPlayers;
    CRadio* localPlayers;
    CRadio* connectionType;
    CStaticText* connectionHeader;
    CStaticText* totalPlayersHeader;
    CStaticText* localPlayersHeader;
    CStaticText* startPrompt;

    void AddChild(CDSView* child) { CDSView_AddChild(child, NULL); }

public:
    enum { ClassId = 0x7d9 };
    // !DECL 0x0040fb90 BEGIN
    static void* CreateObject();
    // !DECL 0x0040fb90 END
    virtual CDSObject* GetOwner() { return this; }
    virtual void ReleaseObject() { delete this; }
    // !DECL 0x0040a860 BEGIN
    void CStartGame1_ApplyHostJoinVisibility();
    // !DECL 0x0040a860 END
    // !DECL 0x0040a970 BEGIN
    void CStartGame1_ApplyJoinModeVisibility(uchar mode);
    // !DECL 0x0040a970 END
    // !DECL 0x0040ae00 BEGIN
    virtual void OnTimer(uint index);
    // !DECL 0x0040ae00 END
    // !DECL 0x0040ae30 BEGIN
    virtual void CDSApp_BroadcastSyntheticEventToChildren(ushort message, uint first, uint second);
    // !DECL 0x0040ae30 END
    // !DECL 0x0040ae90 BEGIN
    virtual void CDSApp_RouteSyntheticCloseEvent(ushort message, uint first, uint second);
    // !DECL 0x0040ae90 END
    // !DECL 0x0040c650 BEGIN
    void CStartGame1_BuildUi(bool redraw);
    // !DECL 0x0040c650 END
    // !DECL 0x0040f400 BEGIN
    CStartGame1() : CWindow(ViewRect(250, 60, 760, 560), false) {
        CStartGame1_BuildUi(false);
    }
    // !DECL 0x0040f400 END
    // !DECL 0x0040f4b0 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x0040f4b0 END
    // !DECL 0x0040f4c0 BEGIN
    // !DECL 0x0040f4c0 END
    // !DECL 0x0040f4d0 BEGIN
    // !DECL 0x0040f4d0 END
    // !DECL 0x0040f4e0 BEGIN
    // !DECL 0x0040f4e0 END
    // !DECL 0x0040f4f0 BEGIN
    // !DECL 0x0040f4f0 END
    // !DECL 0x0040f500 BEGIN
    // !DECL 0x0040f500 END
    // !DECL 0x0040f560 BEGIN
    // !DECL 0x0040f560 END

    // !DECL 0x0040a8c0 BEGIN
    void ApplyLocalPlayersConstraints();
    // !DECL 0x0040a8c0 END
    // !DECL 0x0040a9d0 BEGIN
    void OnTotalPlayersChange(uchar selection);
    // !DECL 0x0040a9d0 END
    // !DECL 0x0040a9f0 BEGIN
    void OnLocalPlayersChange(uchar selection);
    // !DECL 0x0040a9f0 END
};
STATIC_ASSERT(sizeof(CStartGame1) == 0xa8);
#endif
