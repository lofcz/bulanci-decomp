#include "CDSClassRegistry.h"
#include "CDSSimpleException.h"
#include "CDsString.h"
#include <string.h>

extern "C" __declspec(dllimport) int __stdcall MessageBoxW(HWND owner, const wchar_t* text, const wchar_t* caption, uint flags);

CDSClassRegistry* CDSClassRegistry::head;
ClassRegEntry* ClassRegEntry::head;
ClassRegEntry* ClassRegEntry::byId[LookupSize];

// !FUNC 0x0042e8f0 BEGIN
/* 42E8F0-42E909 00019 */
CDSClassRegistry::CDSClassRegistry(uint interfaceId) {
    next = head;
    head = this;
    id = interfaceId;
}
// !FUNC 0x0042e8f0 END

// !FUNC 0x0042e910 BEGIN
/* 42E910-42E95C 0004C */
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
// !FUNC 0x0042e910 END

// !FUNC 0x0042e960 BEGIN
/* 42E960-42E97D 0001D */
bool ClassRegEntry::Contains(const ClassRegEntry* target) const {
    for (const ClassRegEntry* entry = this; entry; entry = entry->base) {
        if (entry == target)
            return true;
    }
    return false;
}
// !FUNC 0x0042e960 END

// !FUNC 0x0042e980 BEGIN
/* 42E980-42E99F 0001F */
CDSInterfaceLink::CDSInterfaceLink(ClassRegEntry* owner, CDSClassRegistry* interfaceType, Cast adjust) {
    next = owner->interfaces;
    owner->interfaces = this;
    type = interfaceType;
    cast = adjust;
}
// !FUNC 0x0042e980 END

// !FUNC 0x0042e9a0 BEGIN
/* 42E9A0-42E9EA 0004A */
IDSInterface* CDSRegisteredObject::TryCast(uint interfaceId) {
    ClassRegEntry* entry = reinterpret_cast<ClassRegEntry*>(objectVtable->getClassTable(this));
    for (; entry; entry = entry->base) {
        for (CDSInterfaceLink* link = entry->interfaces; link; link = link->next) {
            if (link->type->id == interfaceId)
                return link->cast(this);
        }
    }
    return 0;
}
// !FUNC 0x0042e9a0 END

// !FUNC 0x0042e9f0 BEGIN
/* 42E9F0-42EA13 00023 */
IDSInterface* CDSRegisteredObject::CheckedCast(uint interfaceId) {
    IDSInterface* result = TryCast(interfaceId);
    if (!result)
        CDSSimpleException::CDSSimpleException_Throw(3, 5);
    return result;
}
// !FUNC 0x0042e9f0 END

// !FUNC 0x0042ea20 BEGIN
/* 42EA20-42EA36 00016 */
void ClassRegEntry::InitializeClassIdLookup(ClassRegEntry* entry) {
    uint classId = static_cast<uint>(entry->id);
    if (classId < LookupSize)
        byId[classId] = entry;
}
// !FUNC 0x0042ea20 END

// !FUNC 0x0042ef00 BEGIN
/* 42EF00-42EFE2 000E2 */
void* ClassRegEntry::InitializeByClassId(uint classId) {
    if (classId < LookupSize && byId[classId])
        return byId[classId]->factory();

    for (ClassRegEntry* entry = head; entry; entry = entry->next) {
        if (static_cast<uint>(entry->id) == classId)
            return entry->factory();
    }

    CDsString text;
    text.Assign(static_cast<long>(classId));
    const wchar_t* message = text.Data() ? text.Data() : *reinterpret_cast<const wchar_t**>(&PTR_DAT_004afd18);
    MessageBoxW(0, message, L"Text", 0);
    CDSSimpleException::CDSSimpleException_Throw(2, 4);
    return 0;
}
// !FUNC 0x0042ef00 END
