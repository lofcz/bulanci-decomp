#pragma once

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
    static void* CreateObject();
    virtual CDSObject* GetOwner() { return this; }
    virtual void ReleaseObject() { delete this; }
    void CStartGame1_ApplyHostJoinVisibility();
    void CStartGame1_ApplyJoinModeVisibility(uchar mode);
    virtual void OnTimer(uint index);
    virtual void CDSApp_BroadcastSyntheticEventToChildren(ushort message, uint first, uint second);
    virtual void CDSApp_RouteSyntheticCloseEvent(ushort message, uint first, uint second);
    void CStartGame1_BuildUi(bool redraw);
    CStartGame1() : CWindow(ViewRect(250, 60, 760, 560), false) {
        CStartGame1_BuildUi(false);
    }
    virtual ClassRegEntry* GetObjectClassTable();

    void ApplyLocalPlayersConstraints();
    void OnTotalPlayersChange(uchar selection);
    void OnLocalPlayersChange(uchar selection);
};
STATIC_ASSERT(sizeof(CStartGame1) == 0xa8);
