#include "CDSImageMouse.h"
#include "CDSApp.h"

// !FUNC 0x0042ac80 BEGIN
/* 42AC80-42AC86 00006 */
char** CDSImageMouse::GetObjectClassTable() {
    return reinterpret_cast<char**>(&DAT_004b3b74);
}
// !FUNC 0x0042ac80 END

// !FUNC 0x0042aca0 BEGIN
// Compiler-generated IDSReferenced deleting destructor adjustor.
// !FUNC 0x0042aca0 END

// !FUNC 0x0042acb0 BEGIN
// Compiler-generated implicit destructor.
// !FUNC 0x0042acb0 END

// !FUNC 0x0042af00 BEGIN
CDSImageMouse* CDSImageMouse::CreateObject() {
    return new CDSImageMouse;
}
// !FUNC 0x0042af00 END

// !FUNC 0x0042af60 BEGIN
// Compiler-generated scalar deleting destructor.
// !FUNC 0x0042af60 END

// !FUNC 0x0042b9a0 BEGIN
/* 42B9A0-42BA81 000E1 */
void CDSImageMouse::CDSImageMouse_Draw(void* param_1) { STUB_BODY(); }
// !FUNC 0x0042b9a0 END

// !FUNC 0x0042ba90 BEGIN
void CDSImageMouse::CDSImageMouse_Erase() {
    CDSApp* app = static_cast<CDSApp*>(DAT_004b3b88);
    CDSImage::Raster* source = &savedBackground;
    app->GetBackBuffer()->BlitDispatch(&area, source, 0, 0);
    app->CDSApp_AddDirtyRect(&area);
}
// !FUNC 0x0042ba90 END

