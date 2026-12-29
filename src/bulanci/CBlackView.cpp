#include "CBlackView.h"
#include "CDSApp.h"

inline CBlackView::CBlackView() {
    color = 0xffffff;
}
STATIC_ASSERT(sizeof(CBlackView) == 0x6c);

// !FUNC 0x00403520 BEGIN
/* 403520-403526 00006 */
uchar* CBlackView::CBlackView_GetClassTable() {
    return reinterpret_cast<uchar*>(&DAT_004b3428);
}
// !FUNC 0x00403520 END

// !FUNC 0x00404590 BEGIN
/* 404590-4045C6 00036 */
void CBlackView::OnDraw() {
    CDSApp* app = static_cast<CDSApp*>(DAT_004b3b88);
    app->GetBackBuffer()->FillRect(&screenBounds, 0, color);
}
// !FUNC 0x00404590 END

// !FUNC 0x00404e00 BEGIN
/* 404E00-404E78 00078 */
void* __cdecl CBlackView::CreateObject() {
    return new CBlackView;
}
// !FUNC 0x00404e00 END
