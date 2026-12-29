#include "CListBoxItem.h"
#include "CDSClassRegistry.h"

DS_IMPLEMENT_CLASS(CListBoxItem, CItemInfo);

CListBoxItem::CListBoxItem(CDsString label) : CItemInfo(), text(label) {}

CListBoxItem::CListBoxItem(CDsString label, CBulanciConfigStore::Level* level)
    : CItemInfo(level), text(label) {}

CDsString CListBoxItem::GetItemText() const {
    return text;
}
