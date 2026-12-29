#pragma once

#include <globals.h>

struct CDSClassRegistry;
struct CDSInterfaceLink;
struct ClassRegEntry;
class IDSInterface;

#define DS_DECLARE_CLASS(Id) \
    enum { ClassId = Id }; \
    static ClassRegEntry classInfo; \
    static void* __cdecl CreateObject()

class CDSObject {
public:
    enum { ClassId = 1 };
    static ClassRegEntry classInfo;

    virtual ClassRegEntry* GetObjectClassTable();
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
