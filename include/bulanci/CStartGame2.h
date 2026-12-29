#ifndef _C_START_GAME2
#define _C_START_GAME2

#include "CWindow.h"
#include "CDSUpdatedItem.h"

class CEdit;
class CColorSet;
class CGame;
class CStaticText;
class CLevelList;
class CButton;

class CStartGame2 : public CWindow, public IDSUpdated {
    CEdit* playerNames[4];
    CColorSet* colors[4];
    CGame* game;
    CStaticText* caption;
    CStaticText* duplicateWarning;
    CLevelList* levels;
    CButton* startButton;
    bool warningPending;
    bool fieldBD;
    void AddChild(CDSView* child) { CDSView_AddChild(child, 0); }
public:
    // !DECL 0x0040ed20 BEGIN
    /* 40ED20 */ static void* CreateObject();
    // !DECL 0x0040ed20 END
    // !DECL 0x004102d0 BEGIN
    /* 4102D0 */ static void BuildLobbyChatPanel(CDSView* parent, CGame* game, int x, int y);
    // !DECL 0x004102d0 END
	// !DECL 0x0040baa0 BEGIN
	/* 40BAA0 */ CStartGame2();
	// !DECL 0x0040baa0 END
	// !DECL 0x0040bb90 BEGIN
// Implicit virtual destructor.
	// !DECL 0x0040bb90 END
    virtual CDSClassRegistry* GetInterfaceTypeInfo();
    virtual CDSObject* GetOwner();
    virtual void ReleaseObject();
	// !DECL 0x0040bb40 BEGIN
	/* 40BB40 */ virtual ClassRegEntry* GetObjectClassTable();
	// !DECL 0x0040bb40 END
	// !DECL 0x0040bb50 BEGIN
// Compiler-generated deleting destructor thunk at this + 0x70.
	// !DECL 0x0040bb50 END
	// !DECL 0x0040bb60 BEGIN
// Compiler-generated deleting destructor thunk at this + 0x18.
	// !DECL 0x0040bb60 END
	// !DECL 0x0040bb70 BEGIN
// Compiler-generated deleting destructor thunk at this + 0x4.
	// !DECL 0x0040bb70 END
	// !DECL 0x0040bb80 BEGIN
// Compiler-generated deleting destructor thunk at this + 0x10.
	// !DECL 0x0040bb80 END
	// !DECL 0x0040d520 BEGIN
	/* 40D520 */ virtual void OnTimer(uint index);
	// !DECL 0x0040d520 END
	// !DECL 0x0040d570 BEGIN
	/* 40D570 */ void UpdateGamemodeCaption();
	// !DECL 0x0040d570 END
	// !DECL 0x0040d6b0 BEGIN
    /* 40D6B0 */ virtual void OnEvent(ushort message, uint first, uint second);
	// !DECL 0x0040d6b0 END
	// !DECL 0x0040d7e0 BEGIN
    /* 40D7E0 */ virtual void CDSApp_BroadcastSyntheticEventToChildren(ushort message, uint first, uint second);
	// !DECL 0x0040d7e0 END
	// !DECL 0x0040e760 BEGIN
// VC8-generated IDSUpdated GetOwner adjustor.
	// !DECL 0x0040e760 END
	// !DECL 0x0040e770 BEGIN
// VC8-generated IDSUpdated ReleaseObject adjustor.
	// !DECL 0x0040e770 END
	// !DECL 0x0040ed90 BEGIN
// Compiler-generated scalar deleting destructor.
	// !DECL 0x0040ed90 END
	// !DECL 0x0040f610 BEGIN
	/* 40F610 */ virtual bool CanLoseFocus(int reason);
	// !DECL 0x0040f610 END
	// !DECL 0x0040fc20 BEGIN
	/* 40FC20 */ virtual void CDSApp_RouteSyntheticCloseEvent(ushort message, uint first, uint second);
	// !DECL 0x0040fc20 END
	// !DECL 0x004104f0 BEGIN
	/* 4104F0 */ explicit CStartGame2(CGame* owner);
	// !DECL 0x004104f0 END
};

STATIC_ASSERT(sizeof(CStartGame2) == 0xc0);
#endif
