#include "CBlackView.h"

extern "C" const CDSObject::Vtable CBlackView_vftable;
extern "C" const void* const CBlackView_streamableVtable[];
extern "C" const void* const CBlackView_userDataVtable[];

inline CBlackView::CBlackView() {
    extern const EventVtable CBlackView_eventVtable;
    objectVtable = &CBlackView_vftable;
    streamableVtable = CBlackView_streamableVtable;
    eventVtable = &CBlackView_eventVtable;
    userDataVtable = CBlackView_userDataVtable;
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
void CBlackView::OnDraw(void* param_1) { STUB_BODY(); }
// !FUNC 0x00404590 END

// !FUNC 0x00404e00 BEGIN
/* 404E00-404E78 00078 */
CBlackView* CBlackView::CreateObject() {
    return new CBlackView;
}
// !FUNC 0x00404e00 END

