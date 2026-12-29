#include "CHistoryView.h"
#include "_Globals.h"

// !FUNC 0x00422670 BEGIN
/* 422670-4226BC 0004C */
void CHistoryView::CHistoryView_OnEvent(ushort message, uint first, uint second) {
    CDSView* CDSView::*parentLink = &CHistoryView::parent;
    CDSApp_BroadcastSyntheticEventToChildren(message, first, second);
    if (message == 0xf0) {
        reinterpret_cast<_Globals*>(parent->*parentLink)->CMenu_EnableBackgroundState(0);
    } else if (message == 0xf1) {
        reinterpret_cast<_Globals*>(parent->*parentLink)->CMenu_EnableBackgroundState(1);
    }
}
// !FUNC 0x00422670 END

// !FUNC 0x00422a70 BEGIN
/* 422A70-422AC2 00052 */
void* CHistoryView::CHistoryView_ctor(void* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00422a70 END

// !FUNC 0x00422ad0 BEGIN
/* 422AD0-422AD6 00006 */
uchar* CHistoryView::CHistoryView_GetClassTable() {
    return reinterpret_cast<uchar*>(&DAT_004b3928);
}
// !FUNC 0x00422ad0 END

