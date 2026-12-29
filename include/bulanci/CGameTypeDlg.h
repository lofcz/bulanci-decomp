#pragma once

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
    void UpdateAcceptButton();
    virtual void CDSApp_BroadcastSyntheticEventToChildren(ushort message, uint sender, uint data);
    virtual ClassRegEntry* GetObjectClassTable();
    static void* __cdecl CreateObject();

    explicit CGameTypeDlg(const CGame* game);
};
STATIC_ASSERT(sizeof(CGameTypeDlg) == 0x94);
