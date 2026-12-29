#pragma once

#include "CDSObject.h"

class IDSUpdated;

class CDSUpdatedItem : public CDSObject {
public:
    DS_DECLARE_CLASS(CDSUpdatedItem);
    IDSUpdated* owner;

    virtual CDSObject* GetOwner() { return this; }
    virtual void ReleaseObject() {}
};
C_ASSERT(sizeof(CDSUpdatedItem) == 8);
