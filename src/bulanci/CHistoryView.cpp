#include "CHistoryView.h"
#include "CDSClassRegistry.h"
#include "CMenu.h"
#include "GameEvent.h"

// !FUNC 0x0047c080 BEGIN
ClassRegEntry historyViewClass(CHistoryView::ClassId, &viewClass, CHistoryView::CreateObject);
// !FUNC 0x0047c080 END

// !FUNC 0x0047e3e0 BEGIN
// !FUNC 0x0047e3e0 END

// !FUNC 0x00422670 BEGIN
void CHistoryView::CDSApp_BroadcastSyntheticEventToChildren(ushort message, uint first, uint second) {
    CDSView::CDSApp_BroadcastSyntheticEventToChildren(message, first, second);
    if (message == GameEvent::MovieStarted) {
        static_cast<CMenu*>(parent->GetParent())->EnableBackgroundState(false);
    } else if (message == GameEvent::MovieStopped) {
        static_cast<CMenu*>(parent->GetParent())->EnableBackgroundState(true);
    }
}
// !FUNC 0x00422670 END

// !FUNC 0x00422a70 BEGIN
CHistoryView::CHistoryView() : CDSView(CDSRect(0, 0, 530, 510)) {
    EnableEvents(CDSEventRecord::AllEvents & ~CDSEventRecord::Command);
}
// !FUNC 0x00422a70 END

// !FUNC 0x00422ad0 BEGIN
ClassRegEntry* CHistoryView::GetObjectClassTable() {
    return &historyViewClass;
}
// !FUNC 0x00422ad0 END

// !FUNC 0x00422f00 BEGIN
void* CHistoryView::CreateObject() {
    return new CHistoryView;
}
// !FUNC 0x00422f00 END

