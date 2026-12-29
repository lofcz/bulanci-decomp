#include "CDSUpdatedItem.h"
#include "CDSClassRegistry.h"

CDSClassRegistry updatedInterface(IDSUpdated::InterfaceId);

CDSClassRegistry* IDSUpdated::GetInterfaceTypeInfo() {
    return &updatedInterface;
}
