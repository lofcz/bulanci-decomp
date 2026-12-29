#include "CDSStaticTexts.h"
#include "CDSClassRegistry.h"

CDSClassRegistry textsInterface(IDSTexts::InterfaceId);

ClassRegEntry staticTextsClass(CDSStaticTexts::ClassId, &objectClass, CDSStaticTexts::CreateObject);

CDSInterfaceLink staticTextsLink(&staticTextsClass, &textsInterface,
    CastClassInterface<CDSStaticTexts, IDSTexts>);

CDSClassRegistry* IDSTexts::GetInterfaceTypeInfo() {
    return &textsInterface;
}

ClassRegEntry* CDSStaticTexts::GetObjectClassTable() {
    return &staticTextsClass;
}

void* CDSStaticTexts::CreateObject() {
    return new CDSStaticTexts;
}
