#include "CBlackView.h"
#include "CDSClassRegistry.h"
#include "CDSApp.h"

// !FUNC 0x0047b2f0 BEGIN
ClassRegEntry blackViewClass(CBlackView::ClassId, &viewClass, CBlackView::CreateObject);
// !FUNC 0x0047b2f0 END

// !FUNC 0x0047df40 BEGIN
// !FUNC 0x0047df40 END

// !FUNC 0x00403520 BEGIN
ClassRegEntry* CBlackView::GetObjectClassTable() {
    return &blackViewClass;
}
// !FUNC 0x00403520 END

// !FUNC 0x00404590 BEGIN
void CBlackView::Render() {
    dsApp->GetBackBuffer()->FillRect(&screenBounds, 0, opacity);
}
// !FUNC 0x00404590 END

// !FUNC 0x00404e00 BEGIN
void* __cdecl CBlackView::CreateObject() {
    return new CBlackView;
}
// !FUNC 0x00404e00 END
