#include "CSessionItem.h"
#include "CDSClassRegistry.h"

DS_IMPLEMENT_CLASS(CSessionItem, CListBoxItem);

CSessionItem::CSessionItem(const DPSESSIONDESC2* session)
    : CListBoxItem(CDsShortWideConversion(session->lpszSessionNameA).text),
      sessionGuid(session->guidInstance) {}
