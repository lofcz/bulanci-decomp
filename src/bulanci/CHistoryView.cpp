#include "CHistoryView.h"
#include "DialogLayout.h"
#include "CDSClassRegistry.h"
#include "CMenu.h"
#include "GameEvent.h"

DS_IMPLEMENT_CLASS(CHistoryView, CDSView);

void CHistoryView::OnBroadcast(ushort message, uint first, uint second) {
    CDSView::OnBroadcast(message, first, second);
    if (message == GameEvent::MovieStarted) {
        static_cast<CMenu*>(parent->GetParent())->EnableBackgroundState(false);
    } else if (message == GameEvent::MovieStopped) {
        static_cast<CMenu*>(parent->GetParent())->EnableBackgroundState(true);
    }
}

CHistoryView::CHistoryView() : CDSView(CDSRect(0, 0, DialogLayout::PageWidth, 510)) {
    EnableEvents(CDSEventRecord::AllEvents & ~CDSEventRecord::Command);
}
