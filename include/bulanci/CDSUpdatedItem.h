#pragma once

#include "CDSObject.h"

class IDSUpdated;

class CDSUpdatedItem : public CDSObject {
public:
    DS_DECLARE_CLASS(0x53);
    IDSUpdated* owner;

    virtual CDSObject* GetOwner() { return this; }
    virtual void ReleaseObject() {}

    virtual ClassRegEntry* GetObjectClassTable();
};
C_ASSERT(sizeof(CDSUpdatedItem) == 8);
