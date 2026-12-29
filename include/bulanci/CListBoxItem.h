#pragma once

#include "CItemInfo.h"
#include "CDsString.h"

class CListBoxItem : public CItemInfo {
    CDsString text;

public:
    DS_DECLARE_CLASS(0x7de);
    CListBoxItem() {}

    const wchar_t* Text() const { return text.Data(); }

    CDsString GetItemText() const;
    virtual ClassRegEntry* GetObjectClassTable();
    CListBoxItem(CDsString label);

    CListBoxItem(CDsString label, CBulanciConfigStore::Level* level);
};

C_ASSERT(sizeof(CListBoxItem) == 0x14);
