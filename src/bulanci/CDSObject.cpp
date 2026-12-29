#include "CDSObject.h"
#include "CDSClassRegistry.h"

// !FUNC 0x004011e0 BEGIN
/* 4011E0-4011E6 00006 */
char** CDSObject::CDSObject_GetClassTable() {
    return reinterpret_cast<char**>(&DAT_004b7bfc);
}
// !FUNC 0x004011e0 END

// !FUNC 0x00403510 BEGIN
/* 403510-403517 00007 */
void CDSObject::ResetObjectVtable() {
    objectVtable = &CDSObject_vftable;
}
// !FUNC 0x00403510 END

// !FUNC 0x004245c0 BEGIN
/* 4245C0-4245CE 0000E */
void CDSObject::CDSObject_ReleaseViaVtable() {
    if (this)
        objectVtable->destroy(this, 1);
}
// !FUNC 0x004245c0 END

// !FUNC 0x0042ea80 BEGIN
/* 42EA80-42EA95 00015 */
void IDSInterface::AddRef() {
    static_cast<IDSReferenced*>(
        static_cast<CDSRegisteredObject*>(GetOwner())->CheckedCast(1))->AddRef();
}
// !FUNC 0x0042ea80 END
