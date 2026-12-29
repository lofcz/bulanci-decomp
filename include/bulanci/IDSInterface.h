#ifndef BULANCI_IDS_INTERFACE_H
#define BULANCI_IDS_INTERFACE_H

#include "CDSObject.h"

// Type descriptors 0x4ae22c and 0x4ae280 have no standalone vtables.
class __declspec(novtable) IDSInterface {
public:
    virtual uchar* GetInterfaceTypeInfo() = 0;
    virtual CDSObject* GetOwner() = 0;
    virtual void ReleaseObject() = 0;
    virtual ~IDSInterface() {}

    // !DECL 0x0042ea80 BEGIN
    /* 42EA80 */ void AddRef();
    // !DECL 0x0042ea80 END

    void Release() { ReleaseObject(); }
};

class __declspec(novtable) IDSReferenced : public IDSInterface {
public:
    int refCount;

    IDSReferenced() : refCount(1) {}
    void AddRef() { ++refCount; }

    // !DECL 0x00401600 BEGIN
    /* 401600 */ virtual uchar* GetInterfaceTypeInfo();
    // !DECL 0x00401600 END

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
