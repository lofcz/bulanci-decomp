#pragma once

#include "CWindow.h"
#include "IDSUpdated.h"
#include "CRadio.h"
#include "DialogLayout.h"

class CStartGame1 : public CWindow, public IDSUpdated {
    static CDSInterfaceLink updatedLink;

    enum { PanelLeft = 250, PanelTop = 60 };
    enum PlayerSelection { OnePlayer, TwoPlayers, ThreePlayers, FourPlayers };

    CRadio* sessionMode;
    CRadio* totalPlayers;
    CRadio* localPlayers;
    CRadio* connectionType;
    CStaticText* connectionHeader;
    CStaticText* totalPlayersHeader;
    CStaticText* localPlayersHeader;
    CStaticText* startPrompt;

    bool IsTraining() const;

public:
    enum { ClassId = 0x7d9 };
    static ClassRegEntry classInfo;
    static void* CreateObject();
    virtual CDSObject* GetOwner() { return this; }
    virtual void ReleaseObject() { delete this; }
    void UpdateConnectionVisibility();
    void UpdateSessionMode(uchar mode);
    virtual void OnTimer(uint index);
    virtual void OnBroadcast(ushort message, uint first, uint second);
    virtual void OnCommand(ushort message, uint first, uint second);
    void CreateControls(bool redraw);
    CStartGame1()
        : CWindow(ViewRect(PanelLeft, PanelTop, DialogLayout::LobbyRight, DialogLayout::LobbyBottom), false) {
        CreateControls(false);
    }
    virtual ClassRegEntry* GetObjectClassTable();

    void ApplyLocalPlayersConstraints();
    void OnTotalPlayersChange(uchar selection);
    void OnLocalPlayersChange(uchar selection);
};
C_ASSERT(sizeof(CStartGame1) == 0xa8);
