#pragma once

#include "CDSObject.h"
#include "CBulanciConfigStore.h"

class CItemInfo : public CDSObject {
    friend class CListViewer;
    int index;
    CBulanciConfigStore::Level* level;
    uint flags;
public:
    enum { ClassId = 0x7dd, Selected = 1 };
    static ClassRegEntry classInfo;

    virtual void ReleaseObject() { delete this; }
    CBulanciConfigStore::Level* GetLevel() const { return level; }
    bool IsSelected() const { return (flags & Selected) != 0; }

    CItemInfo(CBulanciConfigStore::Level* itemLevel = NULL) : level(itemLevel), flags(0) {}

    virtual ClassRegEntry* GetObjectClassTable();
    virtual CDSObject* GetOwner();

    static void* CreateObject();
};
STATIC_ASSERT(sizeof(CItemInfo) == 0x10);
