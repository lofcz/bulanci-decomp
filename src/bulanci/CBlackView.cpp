#include "CBlackView.h"
#include "CDSClassRegistry.h"
#include "CDSApp.h"

inline CBlackView::CBlackView() {
    color = 0xffffff;
}
STATIC_ASSERT(sizeof(CBlackView) == 0x6c);

// !FUNC 0x0047b2f0 BEGIN
/* 47B2F0-47B315 00025 */
ClassRegEntry blackViewClass(0x7fa, reinterpret_cast<ClassRegEntry*>(&DAT_004b3bac), CBlackView::CreateObject);
// !FUNC 0x0047b2f0 END

// !FUNC 0x0047df40 BEGIN
/* 47DF40-47DF41 00001 */
// Compiler-generated exit callback for blackViewClass.
// !FUNC 0x0047df40 END

// !FUNC 0x00403520 BEGIN
/* 403520-403526 00006 */
char** CBlackView::GetObjectClassTable() {
    return reinterpret_cast<char**>(&blackViewClass);
}
// !FUNC 0x00403520 END

// !FUNC 0x00404590 BEGIN
/* 404590-4045C6 00036 */
void CBlackView::Render() {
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
