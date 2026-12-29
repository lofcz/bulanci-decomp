#include "CDSUpdatedItem.h"
#include "CDSClassRegistry.h"

ClassRegEntry CDSUpdatedItem::classInfo(ClassId, &CDSObject::classInfo, CreateObject);

void* CDSUpdatedItem::CreateObject() {
    return new CDSUpdatedItem;
}

ClassRegEntry* CDSUpdatedItem::GetObjectClassTable() {
    return &classInfo;
}
