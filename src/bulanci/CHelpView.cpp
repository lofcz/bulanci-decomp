#include "CHelpView.h"
#include "DialogLayout.h"
#include "CDSClassRegistry.h"

DS_IMPLEMENT_CLASS(CHelpView, CDSView);

void CHelpView::OnCommand(ushort message, uint first, uint second) {
    CDSView::OnCommand(message, first, second);
}

CHelpView::CHelpView() : CDSView(CDSRect(0, 0, DialogLayout::PageWidth, 490)) {
    EnableEvents(CDSEventRecord::AllEvents);
    EnableOptions(Focusable);
}
