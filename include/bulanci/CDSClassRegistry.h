#pragma once

#include "IDSInterface.h"

struct CDSClassRegistry {
    static CDSClassRegistry* head;
    CDSClassRegistry* next;
    uint id;

    explicit CDSClassRegistry(uint interfaceId);
    ~CDSClassRegistry() {}
};

template<class T>
inline T* CDSObject::CheckedCast(const CDSClassRegistry& type) {
    return static_cast<T*>(CheckedCast(type.id));
}

struct ClassRegEntry {
    typedef void* (__cdecl *Factory)();
    enum { LookupSize = 4096 };

    static ClassRegEntry* head;
    static ClassRegEntry* byId[LookupSize];

    ClassRegEntry* next;
    ClassRegEntry* base;
    uint id;
    Factory factory;
    CDSInterfaceLink* interfaces;

    ClassRegEntry(uint classId, ClassRegEntry* baseClass, Factory create);
    ~ClassRegEntry() {}
    bool IsKindOf(const ClassRegEntry* target) const;
    static void CacheById(ClassRegEntry* entry);
    static void* InitializeByClassId(uint classId);
};

template<class Owner, class Interface>
IDSInterface* CastClassInterface(CDSObject* object) {
    return static_cast<Interface*>(static_cast<Owner*>(object));
}

struct CDSInterfaceLink {
    typedef IDSInterface* (__cdecl *Cast)(CDSObject*);

    CDSClassRegistry* type;
    Cast cast;
    CDSInterfaceLink* next;

    CDSInterfaceLink(ClassRegEntry* owner, CDSClassRegistry* interfaceType, Cast adjust);
    ~CDSInterfaceLink() {}
};

C_ASSERT(sizeof(CDSClassRegistry) == 8);
C_ASSERT(sizeof(ClassRegEntry) == 0x14);
C_ASSERT(sizeof(CDSInterfaceLink) == 12);

#define DS_IMPLEMENT_CLASS(Type, Base) \
    ClassRegEntry* Type::GetObjectClassTable() { return &classInfo; } \
    void* __cdecl Type::CreateObject() { return new Type; } \
    ClassRegEntry Type::classInfo(ClassId, &Base::classInfo, CreateObject)

#define DS_REGISTER_INTERFACE(Type) \
    CDSClassRegistry* Type::GetInterfaceTypeInfo() { return &interfaceInfo; } \
    CDSClassRegistry Type::interfaceInfo(InterfaceId)

#define DS_IMPLEMENT_INTERFACE(Type, Interface, Link) \
    CDSInterfaceLink Type::Link(&classInfo, &Interface::interfaceInfo, CastClassInterface<Type, Interface>)
