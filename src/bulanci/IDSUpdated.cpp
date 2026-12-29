#include "CDSUpdatedItem.h"

// !PROLOGUE BEGIN
#include "CDSClassRegistry.h"
STATIC_ASSERT(sizeof(IDSUpdated) == 0x18);
// !PROLOGUE END

// !FUNC 0x0047c7f0 BEGIN
CDSClassRegistry updatedInterface(5); // IDSUpdated
// !FUNC 0x0047c7f0 END

// !FUNC 0x0047e680 BEGIN
// VC8 generates the exit callback for updatedInterface.
// !FUNC 0x0047e680 END

// !FUNC 0x004034d0 BEGIN
/* 4034D0-4034D6 00006 */
CDSClassRegistry* IDSUpdated::GetInterfaceTypeInfo() {
    return &updatedInterface;
}
// !FUNC 0x004034d0 END
