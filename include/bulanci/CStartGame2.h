#ifndef _C_START_GAME2
#define _C_START_GAME2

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
    // !DECL 0x0040ed20 BEGIN
    static void* CreateObject();
    // !DECL 0x0040ed20 END
    // !DECL 0x004102d0 BEGIN
    static void BuildLobbyChatPanel(CDSView* parent, CGame* game, int x, int y);
    // !DECL 0x004102d0 END
    // !DECL 0x0040baa0 BEGIN
    CStartGame2();
    // !DECL 0x0040baa0 END
    // !DECL 0x0040bb90 BEGIN
    // !DECL 0x0040bb90 END
    virtual CDSObject* GetOwner() { return this; }
    virtual void ReleaseObject() { delete this; }
    // !DECL 0x0040bb40 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x0040bb40 END
    // !DECL 0x0040bb50 BEGIN
    // !DECL 0x0040bb50 END
    // !DECL 0x0040bb60 BEGIN
    // !DECL 0x0040bb60 END
    // !DECL 0x0040bb70 BEGIN
    // !DECL 0x0040bb70 END
    // !DECL 0x0040bb80 BEGIN
    // !DECL 0x0040bb80 END
    // !DECL 0x0040d520 BEGIN
    virtual void OnTimer(uint index);
    // !DECL 0x0040d520 END
    // !DECL 0x0040d570 BEGIN
    void UpdateGamemodeCaption();
    // !DECL 0x0040d570 END
    // !DECL 0x0040d6b0 BEGIN
    virtual void OnEvent(ushort message, uint first, uint second);
    // !DECL 0x0040d6b0 END
    // !DECL 0x0040d7e0 BEGIN
    virtual void CDSApp_BroadcastSyntheticEventToChildren(ushort message, uint first, uint second);
    // !DECL 0x0040d7e0 END
    // !DECL 0x0040e760 BEGIN
    // !DECL 0x0040e760 END
    // !DECL 0x0040e770 BEGIN
    // !DECL 0x0040e770 END
    // !DECL 0x0040ed90 BEGIN
    // !DECL 0x0040ed90 END
    // !DECL 0x0040f610 BEGIN
    virtual bool CanLoseFocus(int reason);
    // !DECL 0x0040f610 END
    // !DECL 0x0040fc20 BEGIN
    virtual void CDSApp_RouteSyntheticCloseEvent(ushort message, uint first, uint second);
    // !DECL 0x0040fc20 END
    // !DECL 0x004104f0 BEGIN
    explicit CStartGame2(CGame* owner);
    // !DECL 0x004104f0 END
};

STATIC_ASSERT(sizeof(CStartGame2) == 0xc0);
#endif
