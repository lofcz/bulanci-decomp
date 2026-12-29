#include "CDSUpdatedItem.h"
#include "CDSClassRegistry.h"

CDSClassRegistry IDSUpdated::interfaceInfo(InterfaceId);

CDSClassRegistry* IDSUpdated::GetInterfaceTypeInfo() {
    return &interfaceInfo;
}
