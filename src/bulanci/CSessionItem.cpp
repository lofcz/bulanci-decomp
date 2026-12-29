#include "CSessionItem.h"
#include "CDSClassRegistry.h"

ClassRegEntry CSessionItem::classInfo(ClassId, &CListBoxItem::classInfo, CreateObject);

ClassRegEntry* CSessionItem::GetObjectClassTable() {
    return &classInfo;
}

CSessionItem::CSessionItem(const DPSESSIONDESC2* session)
    : CListBoxItem(CDsShortWideConversion(session->lpszSessionNameA).text),
      sessionGuid(session->guidInstance) {}

void* CSessionItem::CreateObject() {
    return new CSessionItem;
}
