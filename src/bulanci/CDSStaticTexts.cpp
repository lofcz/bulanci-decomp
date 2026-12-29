#include "CDSStaticTexts.h"
#include "CDSClassRegistry.h"

CDSClassRegistry IDSTexts::interfaceInfo(InterfaceId);

DS_IMPLEMENT_CLASS(CDSStaticTexts, CDSObject);
DS_IMPLEMENT_INTERFACE(CDSStaticTexts, IDSTexts, textsLink);

CDSClassRegistry* IDSTexts::GetInterfaceTypeInfo() {
    return &interfaceInfo;
}
