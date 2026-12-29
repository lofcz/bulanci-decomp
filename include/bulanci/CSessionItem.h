#pragma once

#include "CListBoxItem.h"
#include "DirectPlay.h"

class CSessionItem : public CListBoxItem {
public:
    DS_DECLARE_CLASS(0x7e4);
    GUID sessionGuid;

    CSessionItem() {}

    virtual ClassRegEntry* GetObjectClassTable();
    explicit CSessionItem(const DPSESSIONDESC2* session);
};
C_ASSERT(sizeof(CSessionItem) == 0x24);
