#include "CBlackView.h"
#include "CDSClassRegistry.h"
#include "CDSApp.h"

ClassRegEntry CBlackView::classInfo(ClassId, &CDSView::classInfo, CreateObject);

ClassRegEntry* CBlackView::GetObjectClassTable() {
    return &classInfo;
}

void CBlackView::Render() {
    dsApp->GetBackBuffer()->FillRect(&screenBounds, 0, opacity);
}

void* __cdecl CBlackView::CreateObject() {
    return new CBlackView;
}
