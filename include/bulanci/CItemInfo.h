#ifndef _C_ITEM_INFO
#define _C_ITEM_INFO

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

    // !DECL 0x00403500 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x00403500 END
    // !DECL 0x00434b10 BEGIN
    virtual CDSObject* GetOwner();
    // !DECL 0x00434b10 END

    // !DECL 0x00404c50 BEGIN
    static void* CreateObject();
    // !DECL 0x00404c50 END
};
STATIC_ASSERT(sizeof(CItemInfo) == 0x10);

#endif
