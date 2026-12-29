#include "IDSUserData.h"
#include "CDSClassRegistry.h"

CDSClassRegistry IDSUserData::interfaceInfo(InterfaceId);

CDSClassRegistry* IDSUserData::GetInterfaceTypeInfo() {
    return &interfaceInfo;
}
