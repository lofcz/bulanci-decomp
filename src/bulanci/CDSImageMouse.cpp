#include "CDSImageMouse.h"

// !PROLOGUE BEGIN
#include "CDSClassRegistry.h"
// !PROLOGUE END
#include "CDSApp.h"

// !FUNC 0x0042ac80 BEGIN
/* 42AC80-42AC86 00006 */
ClassRegEntry* CDSImageMouse::GetObjectClassTable() {
    return &DAT_004b3b74;
}
// !FUNC 0x0042ac80 END

// !FUNC 0x0042aca0 BEGIN
// Compiler-generated IDSReferenced deleting destructor adjustor.
// !FUNC 0x0042aca0 END

// !FUNC 0x0042acb0 BEGIN
// Compiler-generated implicit destructor.
// !FUNC 0x0042acb0 END

// !FUNC 0x0042af00 BEGIN
void* __cdecl CDSImageMouse::CreateObject() {
    return new CDSImageMouse;
}
// !FUNC 0x0042af00 END

// !FUNC 0x0042af60 BEGIN
// Compiler-generated scalar deleting destructor.
// !FUNC 0x0042af60 END

// !FUNC 0x0042b9a0 BEGIN
/* 42B9A0-42BA81 000E1 */
void CDSImageMouse::Draw() {
    CDSApp* app = static_cast<CDSApp*>(DAT_004b3b88);
    const int* position = app->mousePosition;
    area.SetOrigin(position);
    area.SetSize(cursor->dimensions);
    const IDSImage::Point& origin = hotspot;
    area.Offset(-origin.x, -origin.y);

    if (!savedBackground.GetColorPlane() || savedBackground.dimensions != cursor->dimensions) {
        savedBackground.FreeBuffers();
        const IDSImage::Point& size = cursor->dimensions;
        savedBackground.CDSImage_Allocate(size.x, size.y, app->GetDisplayFormat(), 0, -1);
    }
    savedBackground.BlitDispatch(0, app->GetBackBuffer(), &area, 0);
    app->GetBackBuffer()->BlitDispatch(&area, cursor, 0, 0);
    app->CDSApp_AddDirtyRect(&area);
}
// !FUNC 0x0042b9a0 END

// !FUNC 0x0042ba90 BEGIN
void CDSImageMouse::Erase() {
    CDSApp* app = static_cast<CDSApp*>(DAT_004b3b88);
    CDSImage::Raster* source = &savedBackground;
    app->GetBackBuffer()->BlitDispatch(&area, source, 0, 0);
    app->CDSApp_AddDirtyRect(&area);
}
// !FUNC 0x0042ba90 END

// !FUNC 0x0047c660 BEGIN
ClassRegEntry DAT_004b3b74(0x35, &DAT_004b3b54, CDSImageMouse::CreateObject);
// !FUNC 0x0047c660 END

// !FUNC 0x0047e5e0 BEGIN
// Compiler-generated cleanup for DAT_004b3b74.
// !FUNC 0x0047e5e0 END
