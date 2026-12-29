#include "CDSStaticTexts.h"
#include "CDSClassRegistry.h"

// !FUNC 0x0047c850 BEGIN
CDSClassRegistry textsInterface(8);
// !FUNC 0x0047c850 END

// !FUNC 0x0047e6b0 BEGIN
// Compiler-generated exit callback for textsInterface.
// !FUNC 0x0047e6b0 END

// !FUNC 0x0047c870 BEGIN
ClassRegEntry staticTextsClass(8, &DAT_004b7bfc, CDSStaticTexts::CreateObject);
// !FUNC 0x0047c870 END

// !FUNC 0x0047e6c0 BEGIN
// Compiler-generated exit callback for staticTextsClass.
// !FUNC 0x0047e6c0 END

// !FUNC 0x0047c8a0 BEGIN
CDSInterfaceLink staticTextsLink(&staticTextsClass, &textsInterface,
    CastClassInterface<CDSStaticTexts, IDSTexts>);
// !FUNC 0x0047c8a0 END

// !FUNC 0x0047e6d0 BEGIN
// Compiler-generated exit callback for staticTextsLink.
// !FUNC 0x0047e6d0 END

// !FUNC 0x00428870 BEGIN
/* 428870-428876 00006 */
CDSClassRegistry* IDSTexts::GetInterfaceTypeInfo() {
    return &textsInterface;
}
// !FUNC 0x00428870 END

// !FUNC 0x00428880 BEGIN
/* 428880-428886 00006 */
ClassRegEntry* CDSStaticTexts::GetObjectClassTable() {
    return &staticTextsClass;
}
// !FUNC 0x00428880 END

// !FUNC 0x0042eeb0 BEGIN
/* 42EEB0-42EED7 00027 */
void* CDSStaticTexts::CreateObject() {
    return new CDSStaticTexts;
}
// !FUNC 0x0042eeb0 END

