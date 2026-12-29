#include "CListBoxItem.h"
#include "CDSClassRegistry.h"

ClassRegEntry CListBoxItem::classInfo(ClassId, &CItemInfo::classInfo, CreateObject);

ClassRegEntry* CListBoxItem::GetObjectClassTable() { return &CListBoxItem::classInfo; }

CListBoxItem::CListBoxItem(CDsString label)
    : CItemInfo(), text(label) {}

CListBoxItem::CListBoxItem(CDsString label, CBulanciConfigStore::Level* level)
    : CItemInfo(level), text(label) {}

CDsString CListBoxItem::GetItemText() const {
    return text;
}

void* CListBoxItem::CreateObject() {
    return new CListBoxItem;
}
