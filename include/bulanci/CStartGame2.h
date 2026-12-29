#pragma once

#include "CWindow.h"
#include "IDSUpdated.h"
#include "GameEvent.h"

class CEdit;
class CColorSet;
class CGame;
class CStaticText;
class CLevelList;
class CButton;

class CStartGame2 : public CWindow, public IDSUpdated {
    static CDSInterfaceLink updatedLink;

    enum { PanelLeft = 230, PanelTop = 50 };
    enum { PromptTimer = 0, PromptBlinkMs = 500 };
    enum { MaxNameLength = 40, PlayerSpacing = 130, ChatWidth = 270 };
    CEdit* playerNames[GameSlot::PlayerCount];
    CColorSet* colors[GameSlot::PlayerCount];
    CGame* game;
    CStaticText* gameTypeCaption;
    CStaticText* startPrompt;
    CLevelList* levels;
    CButton* startButton;
    bool duplicateSerialWarningPending;
    bool duplicateSerialBroadcastPending;

public:
    enum { ClassId = 0x7e7 };
    static ClassRegEntry classInfo;
    static void* CreateObject();
    static void BuildLobbyChatPanel(CDSView* parent, CGame* game, int x, int y);
    CStartGame2();
    virtual CDSObject* GetOwner() { return this; }
    virtual void ReleaseObject() { delete this; }
    virtual ClassRegEntry* GetObjectClassTable();
    virtual void OnTimer(uint index);
    void UpdateGamemodeCaption();
    virtual void OnEvent(ushort message, uint first, uint second);
    virtual void OnBroadcast(ushort message, uint first, uint second);
    virtual bool CanLoseFocus(int reason);
    virtual void OnCommand(ushort message, uint first, uint second);
    explicit CStartGame2(CGame* owner);
};

C_ASSERT(sizeof(CStartGame2) == 0xc0);
