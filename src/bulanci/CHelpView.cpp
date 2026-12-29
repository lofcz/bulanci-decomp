#include "CHelpView.h"
#include "DialogLayout.h"
#include "CDSClassRegistry.h"

ClassRegEntry CHelpView::classInfo(ClassId, &CDSView::classInfo, CreateObject);

void CHelpView::OnCommand(ushort message, uint first, uint second) {
    CDSView::OnCommand(message, first, second);
}

CHelpView::CHelpView() : CDSView(CDSRect(0, 0, DialogLayout::PageWidth, 490)) {
    EnableEvents(CDSEventRecord::AllEvents);
    EnableOptions(Focusable);
}

ClassRegEntry* CHelpView::GetObjectClassTable() {
    return &classInfo;
}

void* __cdecl CHelpView::CreateObject() {
    return new CHelpView;
}
