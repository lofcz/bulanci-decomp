#pragma once

#include "CWindow.h"
#include "CDSUpdatedItem.h"
#include "GameEvent.h"

class CEdit;
class CColorSet;
class CGame;
class CStaticText;
class CLevelList;
class CButton;

class CStartGame2 : public CWindow, public IDSUpdated {
    enum { PromptTimer = 0, PromptBlinkMs = 500, PlayerBackdrop = 0x1001b };
    enum { PaletteSize = 256, MaxNameLength = 40, PlayerSpacing = 130 };
    CEdit* playerNames[GameSlot::PlayerCount];
    CColorSet* colors[GameSlot::PlayerCount];
    CGame* game;
    CStaticText* gameTypeCaption;
    CStaticText* startPrompt;
    CLevelList* levels;
    CButton* startButton;
    bool duplicateSerialPending;
    bool reservedSerialFlag;

    void AddChild(CDSView* child) { CDSView_AddChild(child, NULL); }
public:
    enum { ClassId = 0x7e7 };
    static void* CreateObject();
    static void BuildLobbyChatPanel(CDSView* parent, CGame* game, int x, int y);
    CStartGame2();
    virtual CDSObject* GetOwner() { return this; }
    virtual void ReleaseObject() { delete this; }
    virtual ClassRegEntry* GetObjectClassTable();
    virtual void OnTimer(uint index);
    void UpdateGamemodeCaption();
    virtual void OnEvent(ushort message, uint first, uint second);
    virtual void CDSApp_BroadcastSyntheticEventToChildren(ushort message, uint first, uint second);
    virtual bool CanLoseFocus(int reason);
    virtual void CDSApp_RouteSyntheticCloseEvent(ushort message, uint first, uint second);
    explicit CStartGame2(CGame* owner);
};

STATIC_ASSERT(sizeof(CStartGame2) == 0xc0);
