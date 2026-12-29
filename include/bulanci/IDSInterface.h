#pragma once

#include "CDSObject.h"

class __declspec(novtable) IDSInterface {
public:
    virtual CDSClassRegistry* GetInterfaceTypeInfo() = 0;
    virtual CDSObject* GetOwner() = 0;
    virtual void ReleaseObject() = 0;
    virtual ~IDSInterface() {}

    void AddRef();

    void Release() { ReleaseObject(); }
};

class __declspec(novtable) IDSReferenced : public IDSInterface {
public:
    enum { InterfaceId = 1 };
    int refCount;

    IDSReferenced() : refCount(1) {}
    void AddRef() { ++refCount; }

    virtual CDSClassRegistry* GetInterfaceTypeInfo();

    void ReleaseRef() {
        if (refCount == 1) {
            CDSObject* owner = GetOwner();
            delete owner;
        } else {
            --refCount;
        }
    }
};

STATIC_ASSERT(sizeof(IDSInterface) == 4);
STATIC_ASSERT(sizeof(IDSReferenced) == 8);
