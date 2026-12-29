#include "CHistoryView.h"
#include "CDSClassRegistry.h"
#include "CMenu.h"
#include "GameEvent.h"

ClassRegEntry historyViewClass(CHistoryView::ClassId, &viewClass, CHistoryView::CreateObject);

void CHistoryView::CDSApp_BroadcastSyntheticEventToChildren(ushort message, uint first, uint second) {
    CDSView::CDSApp_BroadcastSyntheticEventToChildren(message, first, second);
    if (message == GameEvent::MovieStarted) {
        static_cast<CMenu*>(parent->GetParent())->EnableBackgroundState(false);
    } else if (message == GameEvent::MovieStopped) {
        static_cast<CMenu*>(parent->GetParent())->EnableBackgroundState(true);
    }
}

CHistoryView::CHistoryView() : CDSView(CDSRect(0, 0, 530, 510)) {
    EnableEvents(CDSEventRecord::AllEvents & ~CDSEventRecord::Command);
}

ClassRegEntry* CHistoryView::GetObjectClassTable() {
    return &historyViewClass;
}

void* CHistoryView::CreateObject() {
    return new CHistoryView;
}
