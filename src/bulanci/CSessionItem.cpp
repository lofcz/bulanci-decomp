#include "CSessionItem.h"
#include "CDSClassRegistry.h"

extern ClassRegEntry listBoxItemClass;

ClassRegEntry sessionItemClass(CSessionItem::ClassId, &listBoxItemClass, CSessionItem::CreateObject);

ClassRegEntry* CSessionItem::GetObjectClassTable() {
    return &sessionItemClass;
}

CSessionItem::CSessionItem(const CDSDirectPlay::Session* session)
    : CListBoxItem(CDsShortWideConversion(session->name).text), sessionGuid(session->instance) {
}

void* CSessionItem::CreateObject() {
    return new CSessionItem;
}
