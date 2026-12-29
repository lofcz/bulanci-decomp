#ifndef BULANCI_CDSCLASSREGISTRY_H
#define BULANCI_CDSCLASSREGISTRY_H

#include "IDSInterface.h"

struct CDSClassRegistry {
    static CDSClassRegistry* head;
    CDSClassRegistry* next;
    uint id;

    // !DECL 0x0042e8f0 BEGIN
    /* 42E8F0 */ CDSClassRegistry(uint interfaceId);
    // !DECL 0x0042e8f0 END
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

    // !DECL 0x0042e910 BEGIN
    /* 42E910 */ ClassRegEntry(int classId, ClassRegEntry* baseClass, Factory create);
    // !DECL 0x0042e910 END
    ~ClassRegEntry() {}
    // !DECL 0x0042e960 BEGIN
    /* 42E960 */ bool Contains(const ClassRegEntry* target) const;
    // !DECL 0x0042e960 END
    // !DECL 0x0042ea20 BEGIN
    /* 42EA20 */ static void InitializeClassIdLookup(ClassRegEntry* entry);
    // !DECL 0x0042ea20 END
    // !DECL 0x0042ef00 BEGIN
    /* 42EF00 */ static void* InitializeByClassId(uint classId);
    // !DECL 0x0042ef00 END
};

template<class Owner, class Interface>
IDSInterface* CastClassInterface(CDSObject* object) {
    return static_cast<Interface*>(reinterpret_cast<Owner*>(object));
}

struct CDSInterfaceLink {
    typedef IDSInterface* (*Cast)(CDSObject*);
    CDSClassRegistry* type;
    Cast cast;
    CDSInterfaceLink* next;

    // !DECL 0x0042e980 BEGIN
    /* 42E980 */ CDSInterfaceLink(ClassRegEntry* owner, CDSClassRegistry* interfaceType, Cast adjust);
    // !DECL 0x0042e980 END
    ~CDSInterfaceLink() {}
};

class CDSRegisteredObject : public CDSObject {
public:
    // !DECL 0x0042e9a0 BEGIN
    /* 42E9A0 */ IDSInterface* TryCast(uint interfaceId);
    // !DECL 0x0042e9a0 END
    // !DECL 0x0042e9f0 BEGIN
    /* 42E9F0 */ IDSInterface* CheckedCast(uint interfaceId);
    // !DECL 0x0042e9f0 END
};

STATIC_ASSERT(sizeof(CDSClassRegistry) == 8);
STATIC_ASSERT(sizeof(ClassRegEntry) == 0x14);
STATIC_ASSERT(sizeof(CDSInterfaceLink) == 12);

#endif
