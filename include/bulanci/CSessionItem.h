#pragma once

#include "CListBoxItem.h"
#include "DirectPlay.h"

class CSessionItem : public CListBoxItem {
public:
    enum { ClassId = 0x7e4 };
    static ClassRegEntry classInfo;
    GUID sessionGuid;

    CSessionItem() {}

    static void* CreateObject();
    virtual ClassRegEntry* GetObjectClassTable();
    explicit CSessionItem(const DPSESSIONDESC2* session);
};
STATIC_ASSERT(sizeof(CSessionItem) == 0x24);
