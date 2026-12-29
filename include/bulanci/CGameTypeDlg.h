#ifndef _C_GAME_TYPE_DLG
#define _C_GAME_TYPE_DLG

#include "CDSView.h"
class CGameTypeDlg : public CDSView {
public:
    struct Selector : CDSView { uchar selected; };
    CDSView* field68;
    CDSView* field6c;
    Selector* gameType;
    CDSView* field74;
    CDSView* labels[3];
    CDSView* options[3];
    CDSView* accept;
    static const Vtable classVtable;
    static const void* const streamableTable[];
    static const EventVtable eventTable;
    static const void* const userDataTable[];
    CGameTypeDlg() : field6c(0) {
        objectVtable = &classVtable;
        streamableVtable = streamableTable;
        eventVtable = &eventTable;
        userDataVtable = userDataTable;
    }
	// !DECL 0x0040aad0 BEGIN
	/* 40AAD0 */ void CGameTypeDlg_RefreshFocusOrEnable();
	// !DECL 0x0040aad0 END
	// !DECL 0x0040ab00 BEGIN
	/* 40AB00 */ void CGameTypeDlg_OnNotify(short param_1, int param_2, uint param_3);
	// !DECL 0x0040ab00 END
	// !DECL 0x0040bc00 BEGIN
	/* 40BC00 */ uchar* CGameTypeDlg_GetClassTable();
	// !DECL 0x0040bc00 END
	// !DECL 0x0040ee40 BEGIN
	/* 40EE40 */ static CGameTypeDlg* CreateObject();
	// !DECL 0x0040ee40 END

	// !DECL 0x0040d930 BEGIN
	/* 40D930 */ uchar CGameTypeDlg_BuildUi(int param_1);
	// !DECL 0x0040d930 END
};
STATIC_ASSERT(sizeof(CGameTypeDlg) == 0x94);

#endif
