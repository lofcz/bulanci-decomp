#pragma once

#include "CWindow.h"
#include "CBulanciConfigStore.h"

class CButton;
class CGame;
class CNumEdit;
class CRadio;
class CStaticText;

class CGameTypeDlg : public CWindow {
    enum { DialogHeight = 218 };
    CRadio* gameType;
    CRadio* weaponMode;
    CStaticText* limitLabels[CBulanciConfigStore::GameTypeCount];
    CNumEdit* limits[CBulanciConfigStore::GameTypeCount];
    CButton* accept;

public:
    enum { ClassId = 0x7f7 };
    static ClassRegEntry classInfo;
    CGameTypeDlg() {}
    void UpdateAcceptButton();
    virtual void OnBroadcast(ushort message, uint sender, uint data);
    virtual ClassRegEntry* GetObjectClassTable();
    static void* __cdecl CreateObject();

    explicit CGameTypeDlg(const CGame* game);
};
STATIC_ASSERT(sizeof(CGameTypeDlg) == 0x94);
