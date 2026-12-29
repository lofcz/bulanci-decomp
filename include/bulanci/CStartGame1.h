#ifndef _C_START_GAME1
#define _C_START_GAME1

#include "CWindow.h"

#include "CDSUpdatedItem.h"
#include "CRadio.h"

class CStartGame1 : public CWindow, public IDSUpdated {
    CRadio* gameType;
    CRadio* totalPlayers;
    CRadio* localPlayers;
    CDSView* hostJoin;
    CDSView* hostHeader;
    CDSView* totalPlayersHeader;
    CDSView* localPlayersHeader;
    CDSView* modalChild;
public:
	// !DECL 0x00401280 BEGIN
	/* 401280 */ static CGame* __stdcall CStartGame1_GetEmbeddedCGamePtr();
	// !DECL 0x00401280 END
	// !DECL 0x0040a860 BEGIN
	/* 40A860 */ void CStartGame1_ApplyHostJoinVisibility(void* param_1);
	// !DECL 0x0040a860 END
	// !DECL 0x0040a970 BEGIN
	/* 40A970 */ uchar CStartGame1_ApplyJoinModeVisibility(char param_1);
	// !DECL 0x0040a970 END
	// !DECL 0x0040ae00 BEGIN
	/* 40AE00 */ virtual void OnTimer(uint index);
	// !DECL 0x0040ae00 END
	// !DECL 0x0040ae30 BEGIN
	/* 40AE30 */ uchar CStartGame1_OnRadioChange(short param_1, void* param_2, uint param_3);
	// !DECL 0x0040ae30 END
	// !DECL 0x0040ae90 BEGIN
	/* 40AE90 */ virtual void CDSApp_RouteSyntheticCloseEvent(ushort message, uint first, uint second);
	// !DECL 0x0040ae90 END
	// !DECL 0x0040c650 BEGIN
	/* 40C650 */ uchar CStartGame1_BuildUi(uchar param_1);
	// !DECL 0x0040c650 END
	// !DECL 0x0040f400 BEGIN
	/* 40F400 */ void* CStartGame1_ctor(void* param_1);
	// !DECL 0x0040f400 END
	// !DECL 0x0040f4b0 BEGIN
	/* 40F4B0 */ virtual char** GetObjectClassTable();
	// !DECL 0x0040f4b0 END
	// !DECL 0x0040f4c0 BEGIN
	/* 40F4C0 */ uchar CStartGame1_ScalarDeletingDtor_thunk_Sub10(uchar param_1);
	// !DECL 0x0040f4c0 END
	// !DECL 0x0040f4d0 BEGIN
	/* 40F4D0 */ uchar CStartGame1_ScalarDeletingDtor_thunk_Sub70(uchar param_1);
	// !DECL 0x0040f4d0 END
	// !DECL 0x0040f4e0 BEGIN
	/* 40F4E0 */ uchar CStartGame1_ScalarDeletingDtor_thunk_Sub18(uchar param_1);
	// !DECL 0x0040f4e0 END
	// !DECL 0x0040f4f0 BEGIN
	/* 40F4F0 */ uchar CStartGame1_AdjustOffsetDtor(uchar param_1);
	// !DECL 0x0040f4f0 END
	// !DECL 0x0040f500 BEGIN
	/* 40F500 */ uchar CStartGame1_dtor(int param_1, uint param_2);
	// !DECL 0x0040f500 END
	// !DECL 0x0040f560 BEGIN
	/* 40F560 */ void* CStartGame1_ScalarDeletingDtor(uchar param_1);
	// !DECL 0x0040f560 END

	// !DECL 0x0040a8c0 BEGIN
	/* 40A8C0 */ uchar ApplyLocalPlayersConstraints(int param_1);
	// !DECL 0x0040a8c0 END
	// !DECL 0x0040a9d0 BEGIN
	/* 40A9D0 */ uchar OnTotalPlayersChange(void* param_1);
	// !DECL 0x0040a9d0 END
	// !DECL 0x0040a9f0 BEGIN
	/* 40A9F0 */ uchar OnLocalPlayersChange(void* param_1);
	// !DECL 0x0040a9f0 END
};
STATIC_ASSERT(sizeof(CStartGame1) == 0xa8);
#endif
