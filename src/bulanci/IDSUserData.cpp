#include "CDSView.h"
#include "CDSClassRegistry.h"

// !FUNC 0x0047c830 BEGIN
CDSClassRegistry userDataInterface(17);
// !FUNC 0x0047c830 END

// !FUNC 0x0047e6a0 BEGIN
// VC8 generates the exit callback for userDataInterface.
// !FUNC 0x0047e6a0 END

// !FUNC 0x00402890 BEGIN
/* 402890-402896 00006 */
CDSClassRegistry* IDSUserData::GetInterfaceTypeInfo() {
    return &userDataInterface;
}
// !FUNC 0x00402890 END
