#pragma once

#include "CDSObject.h"

class IDSUpdated;

class CDSUpdatedItem : public CDSObject {
public:
    enum { ClassId = 0x53 };
    static ClassRegEntry classInfo;
    IDSUpdated* owner;

    virtual CDSObject* GetOwner() { return this; }
    virtual void ReleaseObject() {}
    static void* CreateObject();

    virtual ClassRegEntry* GetObjectClassTable();
};
C_ASSERT(sizeof(CDSUpdatedItem) == 8);
