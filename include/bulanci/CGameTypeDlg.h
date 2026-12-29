#ifndef _C_GAME_TYPE_DLG
#define _C_GAME_TYPE_DLG

#include "CWindow.h"
#include "CBulanciConfigStore.h"

class CRadio;
class CNumEdit;
class CStaticText;
class CButton;

class CGameTypeDlg : public CWindow {
    CRadio* gameType;
    CRadio* weaponMode;
    CStaticText* limitLabels[CBulanciConfigStore::GameTypeCount];
    CNumEdit* limits[CBulanciConfigStore::GameTypeCount];
    CButton* accept;

    void Attach(CDSView* child) { CDSView_AddChild(child, NULL); }

public:
    enum { ClassId = 0x7f7 };
    CGameTypeDlg() {}
    // !DECL 0x0040aad0 BEGIN
    void UpdateAcceptButton();
    // !DECL 0x0040aad0 END
    // !DECL 0x0040ab00 BEGIN
    virtual void CDSApp_BroadcastSyntheticEventToChildren(ushort message, uint sender, uint data);
    // !DECL 0x0040ab00 END
    // !DECL 0x0040bc00 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x0040bc00 END
    // !DECL 0x0040ee40 BEGIN
    static void* __cdecl CreateObject();
    // !DECL 0x0040ee40 END

    // !DECL 0x0040d930 BEGIN
    explicit CGameTypeDlg(const CGame* game);
    // !DECL 0x0040d930 END
};
STATIC_ASSERT(sizeof(CGameTypeDlg) == 0x94);

#endif
