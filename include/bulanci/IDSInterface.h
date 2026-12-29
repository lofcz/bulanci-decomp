#pragma once

#include "CDSObject.h"

#define DS_DECLARE_INTERFACE(Type) \
    enum { InterfaceId = DSInterfaceId::Type }; \
    static CDSClassRegistry interfaceInfo; \
    virtual CDSClassRegistry* GetInterfaceTypeInfo()

class __declspec(novtable) IDSInterface {
public:
    enum { InterfaceId = DSInterfaceId::IDSInterface };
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
    DS_DECLARE_INTERFACE(IDSReferenced);

    IDSReferenced() : referenceCount(1) {}
    int GetReferenceCount() const { return referenceCount; }
    void AddRef() { ++referenceCount; }

    void ReleaseRef() {
        if (referenceCount == 1)
            delete GetOwner();
        else
            --referenceCount;
    }
};

class __declspec(novtable) IDSClonable : public IDSInterface {
public:
    DS_DECLARE_INTERFACE(IDSClonable);

    virtual CDSObject* Clone() = 0;

    template<class T>
    T* CloneAs() {
        return static_cast<T*>(Clone()->CheckedCast(T::InterfaceId));
    }
};

C_ASSERT(sizeof(IDSInterface) == 4);
C_ASSERT(sizeof(IDSReferenced) == 8);
C_ASSERT(sizeof(IDSClonable) == 4);
