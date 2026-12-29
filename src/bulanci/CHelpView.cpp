#include "CHelpView.h"
#include "CDSClassRegistry.h"

// !FUNC 0x0047bf60 BEGIN
/* 47BF60-47BF85 00025 */
ClassRegEntry helpViewClass(0x81d, reinterpret_cast<ClassRegEntry*>(&DAT_004b3bac), CHelpView::CreateObject);
// !FUNC 0x0047bf60 END

// !FUNC 0x0047e380 BEGIN
/* 47E380-47E381 00001 */
// Compiler-generated exit callback for helpViewClass.
// !FUNC 0x0047e380 END

// !FUNC 0x004215b0 BEGIN
/* 4215B0-4215B5 00005 */
void CHelpView::CDSApp_RouteSyntheticCloseEvent(ushort message, uint first, uint second) {
    CDSView::CDSApp_RouteSyntheticCloseEvent(message, first, second);
}
// !FUNC 0x004215b0 END

// !FUNC 0x004218a0 BEGIN
/* 4218A0-4218F7 00057 */
CHelpView::CHelpView() : CDSView(CDSRect(0, 0, 530, 490)) {
    EnableEvents(0x77f);
    EnableOptions(Focusable);
}
// !FUNC 0x004218a0 END

// !FUNC 0x00421900 BEGIN
/* 421900-421906 00006 */
char** CHelpView::GetObjectClassTable() {
    return reinterpret_cast<char**>(&helpViewClass);
}
// !FUNC 0x00421900 END

// !FUNC 0x00421910 BEGIN
// VC8 destructor adjustment for IDSUserData.
// !FUNC 0x00421910 END

// !FUNC 0x00421ba0 BEGIN
/* 421BA0-421C04 00064 */
void* __cdecl CHelpView::CreateObject() {
    return new CHelpView;
}
// !FUNC 0x00421ba0 END
