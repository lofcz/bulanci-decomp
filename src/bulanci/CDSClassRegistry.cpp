#include "CDSClassRegistry.h"
#include "CDSSimpleException.h"
#include "CDsString.h"
#include <string.h>

extern "C" __declspec(dllimport) int __stdcall MessageBoxW(HWND owner, const wchar_t* text, const wchar_t* caption, uint flags);

CDSClassRegistry* CDSClassRegistry::head;
ClassRegEntry* ClassRegEntry::head;
ClassRegEntry* ClassRegEntry::byId[LookupSize];

static CDSClassRegistry unlinkedInterface(11);

CDSClassRegistry::CDSClassRegistry(uint interfaceId) {
    next = head;
    head = this;
    id = interfaceId;
}

ClassRegEntry::ClassRegEntry(int classId, ClassRegEntry* baseClass, Factory create) {
    ClassRegEntry* previous = head;
    if (!previous)
        memset(byId, 0, sizeof(byId));
    next = previous;
    head = this;
    base = baseClass;
    id = classId;
    factory = create;
    interfaces = 0;
}

bool ClassRegEntry::Contains(const ClassRegEntry* target) const {
    for (const ClassRegEntry* entry = this; entry; entry = entry->base) {
        if (entry == target)
            return true;
    }
    return false;
}

CDSInterfaceLink::CDSInterfaceLink(ClassRegEntry* owner, CDSClassRegistry* interfaceType, Cast adjust) {
    next = owner->interfaces;
    owner->interfaces = this;
    type = interfaceType;
    cast = adjust;
}

IDSInterface* CDSObject::TryCast(uint interfaceId) {
    ClassRegEntry* entry = GetObjectClassTable();
    for (; entry; entry = entry->base) {
        for (CDSInterfaceLink* link = entry->interfaces; link; link = link->next) {
            if (link->type->id == interfaceId)
                return link->cast(this);
        }
    }
    return 0;
}

IDSInterface* CDSObject::CheckedCast(uint interfaceId) {
    IDSInterface* result = TryCast(interfaceId);
    if (!result)
        CDSSimpleException::CDSSimpleException_Throw(3, 5);
    return result;
}

void ClassRegEntry::InitializeClassIdLookup(ClassRegEntry* entry) {
    uint classId = static_cast<uint>(entry->id);
    if (classId < LookupSize)
        byId[classId] = entry;
}

void* ClassRegEntry::InitializeByClassId(uint classId) {
    if (classId < LookupSize && byId[classId])
        return byId[classId]->factory();

    for (ClassRegEntry* entry = head; entry; entry = entry->next) {
        if (static_cast<uint>(entry->id) == classId)
            return entry->factory();
    }

    CDsString text;
    text.Assign(static_cast<long>(classId));
    MessageBoxW(0, text.c_str(), L"Text", 0);
    CDSSimpleException::CDSSimpleException_Throw(2, 4);
    return 0;
}
