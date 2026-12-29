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
public:
    static void BuildLobbyChatPanel(CDSView* parent, CGame* game, int x, int y);
	// !DECL 0x0040baa0 BEGIN
	/* 40BAA0 */ CStartGame2();
	// !DECL 0x0040baa0 END
	// !DECL 0x0040bb90 BEGIN
// Implicit virtual destructor.
	// !DECL 0x0040bb90 END
    virtual uchar* GetInterfaceTypeInfo();
    virtual CDSObject* GetOwner();
    virtual void ReleaseObject();
    virtual void OnTimer(uint index);
	// !DECL 0x00405440 BEGIN
	/* 405440 */ uchar CStaticText_SetLayoutAndInvalidate(uint param_1, uint param_2);
	// !DECL 0x00405440 END
	// !DECL 0x0040bb40 BEGIN
	/* 40BB40 */ virtual char** GetObjectClassTable();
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
	/* 40D520 */ void CStartGame2_UpdateDuplicateSerialWarning();
	// !DECL 0x0040d520 END
	// !DECL 0x0040d570 BEGIN
	/* 40D570 */ void CStartGame2_UpdateGamemodeCaption();
	// !DECL 0x0040d570 END
	// !DECL 0x0040d6b0 BEGIN
	/* 40D6B0 */ uchar CStartGame2_OnCustomMsg(ushort param_1, int param_2, uint param_3);
	// !DECL 0x0040d6b0 END
	// !DECL 0x0040d7e0 BEGIN
	/* 40D7E0 */ uchar CStartGame2_OnBroadcast(short param_1, int param_2, uint param_3);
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
	/* 40F610 */ uint CStartGame2_Tick_CheckDuplicateNames(int param_1);
	// !DECL 0x0040f610 END
	// !DECL 0x0040f7d0 BEGIN
	/* 40F7D0 */ uchar CKeybShow_Build(int param_1);
	// !DECL 0x0040f7d0 END
	// !DECL 0x0040fc20 BEGIN
	/* 40FC20 */ uchar CStartGame2_OnCmd(ushort param_1);
	// !DECL 0x0040fc20 END
	// !DECL 0x00412c70 BEGIN
	/* 412C70 */ uchar CGame_NetSendSetAvatar_t03(uchar param_1, void* param_2, char param_3);
	// !DECL 0x00412c70 END
	// !DECL 0x00412cd0 BEGIN
	/* 412CD0 */ uchar CGame_NetSendSlotCount_t04(void* param_1, char param_2);
	// !DECL 0x00412cd0 END
	// !DECL 0x00412d40 BEGIN
	/* 412D40 */ uchar CGame_NetSendAdminByte_t64(void* param_1, char param_2);
	// !DECL 0x00412d40 END
	// !DECL 0x00412e90 BEGIN
	/* 412E90 */ uchar CStartGame2_ApplySetAvatar(uchar param_1, char param_2, void* param_3);
	// !DECL 0x00412e90 END
	// !DECL 0x00412ed0 BEGIN
	/* 412ED0 */ uchar CStartGame2_ApplySlotCountIfChanged(uchar param_1, int param_2, void* param_3);
	// !DECL 0x00412ed0 END
	// !DECL 0x00412f10 BEGIN
	/* 412F10 */ uchar CStartGame2_SetGameTypeAdminByte(char param_1, void* param_2);
	// !DECL 0x00412f10 END
	// !DECL 0x004139b0 BEGIN
	/* 4139B0 */ uchar CGame_NetSendRename_t02(uchar param_1, void* param_2, char param_3);
	// !DECL 0x004139b0 END
	// !DECL 0x00413a80 BEGIN
	/* 413A80 */ uchar CStartGame2_ApplyPlayerRename(uchar param_1, int param_2, void* param_3);
	// !DECL 0x00413a80 END
	// !DECL 0x00414340 BEGIN
	/* 414340 */ uchar CGame_NetSendSetLevel_t05(void* param_1, char param_2);
	// !DECL 0x00414340 END
	// !DECL 0x00414420 BEGIN
	/* 414420 */ uchar CStartGame2_SetSelectedLevel(int param_1, void* param_2);
	// !DECL 0x00414420 END
	// !DECL 0x004224a0 BEGIN
	/* 4224A0 */ static uchar CStartGame2_AssignBindingLabelFromScanCode(uchar param_1, uchar param_2);
	// !DECL 0x004224a0 END

	// !DECL 0x004104f0 BEGIN
	/* 4104F0 */ void* CStartGame2_ctor(uchar param_1);
	// !DECL 0x004104f0 END
};

STATIC_ASSERT(sizeof(CStartGame2) == 0xc0);
#endif
