#include "CBlackView.h"
#include "CDSClassRegistry.h"
#include "CDSApp.h"

ClassRegEntry blackViewClass(CBlackView::ClassId, &viewClass, CBlackView::CreateObject);

ClassRegEntry* CBlackView::GetObjectClassTable() {
    return &blackViewClass;
}

void CBlackView::Render() {
    dsApp->GetBackBuffer()->FillRect(&screenBounds, 0, opacity);
}

void* __cdecl CBlackView::CreateObject() {
    return new CBlackView;
}
