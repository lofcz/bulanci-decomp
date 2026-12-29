#include "CDSView.h"
#include "CDSClassRegistry.h"

CDSClassRegistry userDataInterface(IDSUserData::InterfaceId);

CDSClassRegistry* IDSUserData::GetInterfaceTypeInfo() {
    return &userDataInterface;
}
