#ifndef _C_ITEM_INFO
#define _C_ITEM_INFO

#include "CDSObject.h"

class CItemInfo : public CDSObject {
    friend class CListViewer;
    int index;
    uint associated;
    uint flags;

public:
    virtual void ReleaseObject() { delete this; }
    uint Flags() const { return flags; }
    uint Associated() const { return associated; }

    CItemInfo(uint value = 0) {
        associated = value;
        flags = 0;
    }

	// !DECL 0x00403500 BEGIN
	/* 403500 */ virtual ClassRegEntry* GetObjectClassTable();
	// !DECL 0x00403500 END
	// !DECL 0x00434b10 BEGIN
	/* 434B10 */ virtual CDSObject* GetOwner();
	// !DECL 0x00434b10 END

	// !DECL 0x00404c50 BEGIN
	/* 404C50 */ static void* CreateObject();
	// !DECL 0x00404c50 END
};

#endif
