#include "CHistoryView.h"
#include "CDSClassRegistry.h"
#include "CMenu.h"

// !FUNC 0x0047c080 BEGIN
ClassRegEntry historyViewClass(0x80f, &DAT_004b3bac, CHistoryView::CreateObject);
// !FUNC 0x0047c080 END

// !FUNC 0x0047e3e0 BEGIN
// Generated cleanup for historyViewClass.
// !FUNC 0x0047e3e0 END

// !FUNC 0x00422670 BEGIN
/* 422670-4226BC 0004C */
void CHistoryView::CDSApp_BroadcastSyntheticEventToChildren(ushort message, uint first, uint second) {
    CDSView::CDSApp_BroadcastSyntheticEventToChildren(message, first, second);
    if (message == 0xf0) {
        static_cast<CMenu*>(parent->GetParent())->EnableBackgroundState(false);
    } else if (message == 0xf1) {
        static_cast<CMenu*>(parent->GetParent())->EnableBackgroundState(true);
    }
}
// !FUNC 0x00422670 END

// !FUNC 0x00422a70 BEGIN
/* 422A70-422AC2 00052 */
CHistoryView::CHistoryView() : CDSView(CDSRect(0, 0, 530, 510)) {
    EnableEvents(0x67f);
}
// !FUNC 0x00422a70 END

// !FUNC 0x00422ad0 BEGIN
/* 422AD0-422AD6 00006 */
ClassRegEntry* CHistoryView::GetObjectClassTable() {
    return &historyViewClass;
}
// !FUNC 0x00422ad0 END

// !FUNC 0x00422f00 BEGIN
void* CHistoryView::CreateObject() {
    return new CHistoryView;
}
// !FUNC 0x00422f00 END

