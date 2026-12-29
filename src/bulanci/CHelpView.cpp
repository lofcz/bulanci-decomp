#include "CHelpView.h"

// !FUNC 0x004218a0 BEGIN
/* 4218A0-4218F7 00057 */
CHelpView::CHelpView() : CDSView(CDSRect(0, 0, 530, 490)) {
    eventMask |= 0x77f;
    options |= 1;
}
// !FUNC 0x004218a0 END

// !FUNC 0x00421900 BEGIN
/* 421900-421906 00006 */
uchar* CHelpView::CHelpView_GetClassTable() {
    return reinterpret_cast<uchar*>(&DAT_004b38c0);
}
// !FUNC 0x00421900 END

// !FUNC 0x00421ba0 BEGIN
/* 421BA0-421C04 00064 */
void* __cdecl CHelpView::CreateObject() {
    return new CHelpView;
}
// !FUNC 0x00421ba0 END
