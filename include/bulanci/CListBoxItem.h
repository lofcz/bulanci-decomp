#ifndef _C_LIST_BOX_ITEM
#define _C_LIST_BOX_ITEM

#include "CItemInfo.h"
#include "CDsString.h"

class CListBoxItem : public CItemInfo {
    CDsString text;

public:
    enum { ClassId = 0x7de };
    CListBoxItem() {}

    // !DECL 0x00406690 BEGIN
    static void* CreateObject();
    // !DECL 0x00406690 END
    const wchar_t* Text() const { return text.Data(); }

    // !DECL 0x00404c80 BEGIN
    CDsString GetItemText() const;
    // !DECL 0x00404c80 END
    // !DECL 0x00404c70 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x00404c70 END
    // !DECL 0x00404cb0 BEGIN
    // !DECL 0x00404cb0 END
    // !DECL 0x004066c0 BEGIN
    // !DECL 0x004066c0 END
    // !DECL 0x0040b640 BEGIN
    CListBoxItem(CDsString label);
    // !DECL 0x0040b640 END

    // !DECL 0x0040b6d0 BEGIN
    CListBoxItem(CDsString label, uint data);
    // !DECL 0x0040b6d0 END
};

STATIC_ASSERT(sizeof(CListBoxItem) == 0x14);
#endif
