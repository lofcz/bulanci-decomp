#include "CItemInfo.h"
#include "CDSClassRegistry.h"

DS_IMPLEMENT_CLASS(CItemInfo, CDSObject);

CDSObject* CItemInfo::GetOwner() {
    return this;
}
