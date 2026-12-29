#pragma once

#include <globals.h>
#include "DSObjectIds.h"

struct CDSClassRegistry;
struct CDSInterfaceLink;
struct ClassRegEntry;
class IDSInterface;

#define DS_DECLARE_CLASS_INFO(Type) \
    enum { ClassId = DSClassId::Type }; \
    static ClassRegEntry classInfo; \
    virtual ClassRegEntry* GetObjectClassTable()

#define DS_DECLARE_CLASS(Type) \
    DS_DECLARE_CLASS_INFO(Type); \
    static void* __cdecl CreateObject()

class CDSObject {
public:
    DS_DECLARE_CLASS_INFO(CDSObject);

    virtual ~CDSObject() {}
    virtual void ReleaseObject();

    IDSInterface* TryCast(uint interfaceId);
    IDSInterface* CheckedCast(uint interfaceId);

    template<class T>
    T* CheckedCast() {
        return static_cast<T*>(CheckedCast(T::InterfaceId));
    }

    template<class T>
    T* CheckedCast(const CDSClassRegistry& type);

    template<class T>
    T* TryCast() {
        return static_cast<T*>(TryCast(T::InterfaceId));
    }
};

C_ASSERT(sizeof(CDSObject) == 4);
