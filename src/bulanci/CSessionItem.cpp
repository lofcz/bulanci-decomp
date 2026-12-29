#include "CSessionItem.h"
#include "CDSClassRegistry.h"

extern ClassRegEntry listBoxItemClass;

ClassRegEntry sessionItemClass(CSessionItem::ClassId, &listBoxItemClass, CSessionItem::CreateObject);

ClassRegEntry* CSessionItem::GetObjectClassTable() {
    return &sessionItemClass;
}

CSessionItem::CSessionItem(const DPSESSIONDESC2* session)
    : CListBoxItem(CDsShortWideConversion(session->lpszSessionNameA).text), sessionGuid(session->guidInstance) {
}

void* CSessionItem::CreateObject() {
    return new CSessionItem;
}
