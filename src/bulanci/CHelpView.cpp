#include "CHelpView.h"
#include "CDSClassRegistry.h"

// !FUNC 0x0047bf60 BEGIN
ClassRegEntry helpViewClass(CHelpView::ClassId, &viewClass, CHelpView::CreateObject);
// !FUNC 0x0047bf60 END

// !FUNC 0x0047e380 BEGIN
// !FUNC 0x0047e380 END

// !FUNC 0x004215b0 BEGIN
void CHelpView::CDSApp_RouteSyntheticCloseEvent(ushort message, uint first, uint second) {
    CDSView::CDSApp_RouteSyntheticCloseEvent(message, first, second);
}
// !FUNC 0x004215b0 END

// !FUNC 0x004218a0 BEGIN
CHelpView::CHelpView() : CDSView(CDSRect(0, 0, 530, 490)) {
    EnableEvents(CDSEventRecord::AllEvents);
    EnableOptions(Focusable);
}
// !FUNC 0x004218a0 END

// !FUNC 0x00421900 BEGIN
ClassRegEntry* CHelpView::GetObjectClassTable() {
    return &helpViewClass;
}
// !FUNC 0x00421900 END

// !FUNC 0x00421910 BEGIN
// !FUNC 0x00421910 END

// !FUNC 0x00421ba0 BEGIN
void* __cdecl CHelpView::CreateObject() {
    return new CHelpView;
}
// !FUNC 0x00421ba0 END
