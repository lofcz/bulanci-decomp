#ifndef _C_SESSION_ITEM
#define _C_SESSION_ITEM

#include "CListBoxItem.h"
#include "CDSDirectPlay.h"

class CSessionItem : public CListBoxItem {
public:
    enum { ClassId = 0x7e4 };
    GUID sessionGuid;

    CSessionItem() {}

    // !DECL 0x0040e880 BEGIN
    static void* CreateObject();
    // !DECL 0x0040e880 END
    // !DECL 0x0040b770 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x0040b770 END
    // !DECL 0x0040e8b0 BEGIN
    explicit CSessionItem(const CDSDirectPlay::Session* session);
    // !DECL 0x0040e8b0 END
};
STATIC_ASSERT(sizeof(CSessionItem) == 0x24);

#endif
