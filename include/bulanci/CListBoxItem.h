#pragma once

#include "CItemInfo.h"
#include "CDsString.h"

class CListBoxItem : public CItemInfo {
    CDsString text;
public:
    enum { ClassId = 0x7de };
    static ClassRegEntry classInfo;
    CListBoxItem() {}

    static void* CreateObject();
    const wchar_t* Text() const { return text.Data(); }

    CDsString GetItemText() const;
    virtual ClassRegEntry* GetObjectClassTable();
    CListBoxItem(CDsString label);

    CListBoxItem(CDsString label, CBulanciConfigStore::Level* level);
};

STATIC_ASSERT(sizeof(CListBoxItem) == 0x14);
