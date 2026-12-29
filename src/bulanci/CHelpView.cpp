#include "CHelpView.h"
#include "CDSClassRegistry.h"

ClassRegEntry helpViewClass(CHelpView::ClassId, &viewClass, CHelpView::CreateObject);

void CHelpView::CDSApp_RouteSyntheticCloseEvent(ushort message, uint first, uint second) {
    CDSView::CDSApp_RouteSyntheticCloseEvent(message, first, second);
}

CHelpView::CHelpView() : CDSView(CDSRect(0, 0, 530, 490)) {
    EnableEvents(CDSEventRecord::AllEvents);
    EnableOptions(Focusable);
}

ClassRegEntry* CHelpView::GetObjectClassTable() {
    return &helpViewClass;
}

void* __cdecl CHelpView::CreateObject() {
    return new CHelpView;
}
