#include "CDSStaticTexts.h"
#include "CDSClassRegistry.h"

// !FUNC 0x0047c850 BEGIN
CDSClassRegistry textsInterface(IDSTexts::InterfaceId);
// !FUNC 0x0047c850 END

// !FUNC 0x0047e6b0 BEGIN
// !FUNC 0x0047e6b0 END

// !FUNC 0x0047c870 BEGIN
ClassRegEntry staticTextsClass(CDSStaticTexts::ClassId, &objectClass, CDSStaticTexts::CreateObject);
// !FUNC 0x0047c870 END

// !FUNC 0x0047e6c0 BEGIN
// !FUNC 0x0047e6c0 END

// !FUNC 0x0047c8a0 BEGIN
CDSInterfaceLink staticTextsLink(&staticTextsClass, &textsInterface,
    CastClassInterface<CDSStaticTexts, IDSTexts>);
// !FUNC 0x0047c8a0 END

// !FUNC 0x0047e6d0 BEGIN
// !FUNC 0x0047e6d0 END

// !FUNC 0x00428870 BEGIN
CDSClassRegistry* IDSTexts::GetInterfaceTypeInfo() {
    return &textsInterface;
}
// !FUNC 0x00428870 END

// !FUNC 0x00428880 BEGIN
ClassRegEntry* CDSStaticTexts::GetObjectClassTable() {
    return &staticTextsClass;
}
// !FUNC 0x00428880 END

// !FUNC 0x0042eeb0 BEGIN
void* CDSStaticTexts::CreateObject() {
    return new CDSStaticTexts;
}
// !FUNC 0x0042eeb0 END

