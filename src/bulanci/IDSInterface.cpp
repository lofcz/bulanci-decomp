#include "CDSClassRegistry.h"

CDSClassRegistry IDSInterface::interfaceInfo(InterfaceId);
CDSClassRegistry IDSReferenced::interfaceInfo(InterfaceId);
CDSClassRegistry IDSClonable::interfaceInfo(InterfaceId);

CDSClassRegistry* IDSReferenced::GetInterfaceTypeInfo() {
    return &interfaceInfo;
}

CDSClassRegistry* IDSClonable::GetInterfaceTypeInfo() {
    return &interfaceInfo;
}
