#ifndef _C_GAME_TYPE_DLG
#define _C_GAME_TYPE_DLG

#include "CWindow.h"
#include "CRadio.h"
class CGameTypeDlg : public CWindow {
    void Attach(CDSView* child) { CDSView_AddChild(child, 0); }
public:
    CGameTypeDlg() {}
    CRadio* gameType;
    CRadio* secondary;
    CDSView* labels[3];
    CDSView* options[3];
    CDSView* accept;
	// !DECL 0x0040aad0 BEGIN
	/* 40AAD0 */ void UpdateAcceptButton();
	// !DECL 0x0040aad0 END
	// !DECL 0x0040ab00 BEGIN
	/* 40AB00 */ virtual void CDSApp_BroadcastSyntheticEventToChildren(ushort message, uint sender, uint data);
	// !DECL 0x0040ab00 END
	// !DECL 0x0040bc00 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x0040bc00 END
	// !DECL 0x0040ee40 BEGIN
	/* 40EE40 */ static CGameTypeDlg* CreateObject();
	// !DECL 0x0040ee40 END

	// !DECL 0x0040d930 BEGIN
	/* 40D930 */ explicit CGameTypeDlg(const CGame* game);
	// !DECL 0x0040d930 END
};
STATIC_ASSERT(sizeof(CGameTypeDlg) == 0x94);

#endif
