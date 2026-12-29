#ifndef _C_ITEM_INFO
#define _C_ITEM_INFO

#include "CDSObject.h"

class CItemInfo : public CDSObject {
    struct Vtable : public CDSObject::Vtable {
        CItemInfo* (__thiscall *getItem)(CItemInfo*);
    };
    static const Vtable classVtable;
    uint field04;
    uint field08;
    uint field0c;

public:
    CItemInfo() {
        objectVtable = &classVtable;
        field08 = 0;
        field0c = 0;
    }

	// !DECL 0x00403500 BEGIN
	/* 403500 */ uchar* CItemInfo_GetTypeInfo();
	// !DECL 0x00403500 END
	// !DECL 0x00434b10 BEGIN
	/* 434B10 */ CItemInfo* CDSObject_GetThis();
	// !DECL 0x00434b10 END

	// !DECL 0x00404c50 BEGIN
	/* 404C50 */ static CItemInfo* CreateObject();
	// !DECL 0x00404c50 END
};

#endif
