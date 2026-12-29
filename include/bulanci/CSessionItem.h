#pragma once

#include "CListBoxItem.h"
#include "CDSDirectPlay.h"

class CSessionItem : public CListBoxItem {
public:
    enum { ClassId = 0x7e4 };
    GUID sessionGuid;

    CSessionItem() {}

    static void* CreateObject();
    virtual ClassRegEntry* GetObjectClassTable();
    explicit CSessionItem(const CDSDirectPlay::Session* session);
};
STATIC_ASSERT(sizeof(CSessionItem) == 0x24);
