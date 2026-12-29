#pragma once

#include "IDSInterface.h"

struct CDSClassRegistry {
    static CDSClassRegistry* head;
    CDSClassRegistry* next;
    uint id;

    CDSClassRegistry(uint interfaceId);
    ~CDSClassRegistry() {}
};

struct CDSInterfaceLink;
struct ClassRegEntry {
    typedef void* (*Factory)();
    static ClassRegEntry* head;
    enum { LookupSize = 4096 };
    static ClassRegEntry* byId[LookupSize];

    ClassRegEntry* next;
    ClassRegEntry* base;
    int id;
    Factory factory;
    CDSInterfaceLink* interfaces;

    ClassRegEntry(int classId, ClassRegEntry* baseClass, Factory create);
    ~ClassRegEntry() {}
    bool Contains(const ClassRegEntry* target) const;
    static void InitializeClassIdLookup(ClassRegEntry* entry);
    static void* InitializeByClassId(uint classId);
};

template<class Owner, class Interface>
IDSInterface* CastClassInterface(CDSObject* object) {
    return static_cast<Interface*>(static_cast<Owner*>(object));
}

struct CDSInterfaceLink {
    typedef IDSInterface* (*Cast)(CDSObject*);
    CDSClassRegistry* type;
    Cast cast;
    CDSInterfaceLink* next;

    CDSInterfaceLink(ClassRegEntry* owner, CDSClassRegistry* interfaceType, Cast adjust);
    ~CDSInterfaceLink() {}
};

STATIC_ASSERT(sizeof(CDSClassRegistry) == 8);
STATIC_ASSERT(sizeof(ClassRegEntry) == 0x14);
STATIC_ASSERT(sizeof(CDSInterfaceLink) == 12);
