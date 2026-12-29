#include "CDSStaticTexts.h"
#include "CDSClassRegistry.h"

CDSClassRegistry IDSTexts::interfaceInfo(InterfaceId);

ClassRegEntry CDSStaticTexts::classInfo(ClassId, &CDSObject::classInfo, CreateObject);

CDSInterfaceLink staticTextsLink(&CDSStaticTexts::classInfo, &IDSTexts::interfaceInfo,
    CastClassInterface<CDSStaticTexts, IDSTexts>);

CDSClassRegistry* IDSTexts::GetInterfaceTypeInfo() {
    return &interfaceInfo;
}

ClassRegEntry* CDSStaticTexts::GetObjectClassTable() {
    return &classInfo;
}

void* CDSStaticTexts::CreateObject() {
    return new CDSStaticTexts;
}
