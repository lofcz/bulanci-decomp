#ifndef _C_ITEM_INFO
#define _C_ITEM_INFO

#include "CDSObject.h"

class CItemInfo : public CDSObject::VirtualBase {
    uint field04;
    uint field08;
    uint field0c;

public:
    virtual void ReleaseObject() { delete this; }

    CItemInfo(uint value = 0) {
        field08 = value;
        field0c = 0;
    }

	// !DECL 0x00403500 BEGIN
	/* 403500 */ virtual char** GetObjectClassTable();
	// !DECL 0x00403500 END
	// !DECL 0x00434b10 BEGIN
	/* 434B10 */ virtual CItemInfo* GetItem();
	// !DECL 0x00434b10 END

	// !DECL 0x00404c50 BEGIN
	/* 404C50 */ static CItemInfo* CreateObject();
	// !DECL 0x00404c50 END
};

#endif
