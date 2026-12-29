#pragma once

#include "CDSObject.h"

class __declspec(novtable) IDSInterface {
public:
    enum { InterfaceId = 0 };
    static CDSClassRegistry interfaceInfo;

    virtual CDSClassRegistry* GetInterfaceTypeInfo() = 0;
    virtual CDSObject* GetOwner() = 0;
    virtual void ReleaseObject() = 0;
    virtual ~IDSInterface() {}

    template<class T>
    T* GetOwnerAs() {
        return static_cast<T*>(GetOwner()->CheckedCast(T::InterfaceId));
    }

    void AddRef();
    void Release() { ReleaseObject(); }
};

class __declspec(novtable) IDSReferenced : public IDSInterface {
    int referenceCount;

public:
    enum { InterfaceId = 1 };
    static CDSClassRegistry interfaceInfo;

    IDSReferenced() : referenceCount(1) {}
    int GetReferenceCount() const { return referenceCount; }
    void AddRef() { ++referenceCount; }

    virtual CDSClassRegistry* GetInterfaceTypeInfo();

    void ReleaseRef() {
        if (referenceCount == 1)
            delete GetOwner();
        else
            --referenceCount;
    }
};

class __declspec(novtable) IDSClonable : public IDSInterface {
public:
    enum { InterfaceId = 2 };
    static CDSClassRegistry interfaceInfo;

    virtual CDSClassRegistry* GetInterfaceTypeInfo();
    virtual CDSObject* Clone() = 0;

    template<class T>
    T* CloneAs() {
        return static_cast<T*>(Clone()->CheckedCast(T::InterfaceId));
    }
};

STATIC_ASSERT(sizeof(IDSInterface) == 4);
STATIC_ASSERT(sizeof(IDSReferenced) == 8);
STATIC_ASSERT(sizeof(IDSClonable) == 4);
