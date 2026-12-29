#ifndef BULANCI_IDS_INTERFACE_H
#define BULANCI_IDS_INTERFACE_H

#include "CDSObject.h"

// The common interface slots return the owning object before releasing it.
class IDSInterface {
public:
    virtual uchar* GetInterfaceTypeInfo() = 0;
    virtual CDSObject* GetOwner() = 0;
    virtual void Release() = 0;
    virtual ~IDSInterface() = 0;
};

class IDSReferenced : public IDSInterface {
public:
    int refCount;

    void ReleaseRef() {
        if (refCount == 1) {
            CDSObject* owner = GetOwner();
            if (owner)
                owner->objectVtable->destroy(owner, 1);
        } else {
            --refCount;
        }
    }
};

STATIC_ASSERT(sizeof(IDSInterface) == 4);
STATIC_ASSERT(sizeof(IDSReferenced) == 8);

#endif
