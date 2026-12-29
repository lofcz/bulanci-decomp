#include "CDSClassRegistry.h"
#include "CDSSimpleException.h"
#include "CDsString.h"
#include <string.h>

CDSClassRegistry* CDSClassRegistry::head;
ClassRegEntry* ClassRegEntry::head;
ClassRegEntry* ClassRegEntry::byId[LookupSize];

static CDSClassRegistry unlinkedInterface(DSInterfaceId::Unlinked);

CDSClassRegistry::CDSClassRegistry(uint interfaceId) {
    next = head;
    head = this;
    id = interfaceId;
}

ClassRegEntry::ClassRegEntry(uint classId, ClassRegEntry* baseClass, Factory create) {
    if (!head)
        memset(byId, 0, sizeof(byId));
    next = head;
    head = this;
    base = baseClass;
    id = classId;
    factory = create;
    interfaces = 0;
}

bool ClassRegEntry::IsKindOf(const ClassRegEntry* target) const {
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

void ClassRegEntry::CacheById(ClassRegEntry* entry) {
    if (entry->id < LookupSize)
        byId[entry->id] = entry;
}

void* ClassRegEntry::InitializeByClassId(uint classId) {
    if (classId < LookupSize && byId[classId])
        return byId[classId]->factory();

    for (ClassRegEntry* entry = head; entry; entry = entry->next) {
        if (entry->id == classId)
            return entry->factory();
    }

    CDsString missingClass;
    missingClass.Assign(static_cast<long>(classId));
    MessageBoxW(NULL, missingClass.c_str(), L"Text", MB_OK);
    CDSSimpleException::Throw(CDSSimpleException::NoFactory, GameText::ClassNotFound);
    return 0;
}
