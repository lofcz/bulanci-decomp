#pragma once

#include "CDSObject.h"

class CItemInfo : public CDSObject {
    friend class CListViewer;
    int index;
    uint itemData;
    uint flags;
public:
    enum { ClassId = 0x7dd, Selected = 1 };

    virtual void ReleaseObject() { delete this; }
    uint Flags() const { return flags; }
    uint Associated() const { return itemData; }
    bool IsSelected() const { return (flags & Selected) != 0; }

    CItemInfo(uint data = 0) : itemData(data), flags(0) {}

    virtual ClassRegEntry* GetObjectClassTable();
    virtual CDSObject* GetOwner();

    static void* CreateObject();
};
STATIC_ASSERT(sizeof(CItemInfo) == 0x10);
