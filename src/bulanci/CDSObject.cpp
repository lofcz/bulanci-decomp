#include "CDSObject.h"
#include "CDSClassRegistry.h"

// !FUNC 0x0047c720 BEGIN
ClassRegEntry DAT_004b7bfc(0x1, 0, 0);
// !FUNC 0x0047c720 END

// !FUNC 0x0047e620 BEGIN
// VC8 generates the exit callback for DAT_004b7bfc.
// !FUNC 0x0047e620 END

// !FUNC 0x004011e0 BEGIN
/* 4011E0-4011E6 00006 */
char** CDSObject::GetObjectClassTable() {
    return reinterpret_cast<char**>(&DAT_004b7bfc);
}
// !FUNC 0x004011e0 END

// !FUNC 0x004245c0 BEGIN
/* 4245C0-4245CE 0000E */
void CDSObject::ReleaseObject() {
    delete this;
}
// !FUNC 0x004245c0 END

// !FUNC 0x0042ea80 BEGIN
/* 42EA80-42EA95 00015 */
void IDSInterface::AddRef() {
    static_cast<IDSReferenced*>(GetOwner()->CheckedCast(1))->AddRef();
}
// !FUNC 0x0042ea80 END
