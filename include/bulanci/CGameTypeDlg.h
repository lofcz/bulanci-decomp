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
    DS_DECLARE_CLASS(0x7f7);
    CGameTypeDlg() {}
    void UpdateAcceptButton();
    virtual void OnBroadcast(ushort message, uint sender, uint data);
    virtual ClassRegEntry* GetObjectClassTable();

    explicit CGameTypeDlg(const CGame* game);
};
C_ASSERT(sizeof(CGameTypeDlg) == 0x94);
