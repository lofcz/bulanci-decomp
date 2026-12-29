#include "CDSChained.h"
#include "CDSClassRegistry.h"

// !PROLOGUE BEGIN
// !PROLOGUE END

// !FUNC 0x0047c970 BEGIN
ClassRegEntry chainedClass(CDSChained::ClassId, &objectClass, CDSChained::CreateObject);
// !FUNC 0x0047c970 END

// !FUNC 0x0047e730 BEGIN
// !FUNC 0x0047e730 END

// !FUNC 0x0047c9a0 BEGIN
CDSInterfaceLink chainedStreamable(&chainedClass, &streamableInterface,
    CastClassInterface<CDSChained, IDSStreamable>);
// !FUNC 0x0047c9a0 END

// !FUNC 0x0047e740 BEGIN
// !FUNC 0x0047e740 END

// !FUNC 0x0042fca0 BEGIN
void* CDSChained::CreateObject() {
    return new CDSChained;
}
// !FUNC 0x0042fca0 END

// !FUNC 0x004032c0 BEGIN
ClassRegEntry* CDSChained::GetObjectClassTable() {
    return &chainedClass;
}
// !FUNC 0x004032c0 END

// !FUNC 0x0042f8a0 BEGIN
CDSChained::~CDSChained() {}
// !FUNC 0x0042f8a0 END

// !FUNC 0x00433dc0 BEGIN
// !FUNC 0x00433dc0 END

// !FUNC 0x00433dd0 BEGIN
// !FUNC 0x00433dd0 END
