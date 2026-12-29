#include "CDSChained.h"
#include "CDSClassRegistry.h"

// !PROLOGUE BEGIN
STATIC_ASSERT(sizeof(CDSChained) == 0x10);
// !PROLOGUE END

// !FUNC 0x0047c970 BEGIN
ClassRegEntry DAT_004b7cb8(0x50, &DAT_004b7bfc, CDSChained::CreateObject);
// !FUNC 0x0047c970 END

// !FUNC 0x0047e730 BEGIN
// VC8 generates the exit callback for DAT_004b7cb8.
// !FUNC 0x0047e730 END

// !FUNC 0x0047c9a0 BEGIN
CDSInterfaceLink chainedStreamable(&DAT_004b7cb8, &DAT_004b7cd8,
    CastClassInterface<CDSChained, IDSStreamable>);
// !FUNC 0x0047c9a0 END

// !FUNC 0x0047e740 BEGIN
// VC8 generates the exit callback for chainedStreamable.
// !FUNC 0x0047e740 END

// !FUNC 0x0042fca0 BEGIN
/* 42FCA0-42FCC7 00027 */
void* CDSChained::CreateObject() {
    return new CDSChained;
}
// !FUNC 0x0042fca0 END

// !FUNC 0x004032c0 BEGIN
/* 4032C0-4032C6 00006 */
char** CDSChained::GetObjectClassTable() {
    return reinterpret_cast<char**>(&DAT_004b7cb8);
}
// !FUNC 0x004032c0 END

// !FUNC 0x0042f8a0 BEGIN
/* 42F8A0-42F8AE 0000E */
CDSChained::~CDSChained() {}
// !FUNC 0x0042f8a0 END

// !FUNC 0x00433dc0 BEGIN
// Generated from the virtual destructor.
// !FUNC 0x00433dc0 END

// !FUNC 0x00433dd0 BEGIN
// Generated from the virtual destructor.
// !FUNC 0x00433dd0 END

