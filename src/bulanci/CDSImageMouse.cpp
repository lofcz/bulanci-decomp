#include "CDSImageMouse.h"

// !PROLOGUE BEGIN
#include "CDSClassRegistry.h"
// !PROLOGUE END
#include "CDSApp.h"

// !FUNC 0x0042ac80 BEGIN
ClassRegEntry* CDSImageMouse::GetObjectClassTable() {
    return &imageMouseClass;
}
// !FUNC 0x0042ac80 END

// !FUNC 0x0042aca0 BEGIN
// !FUNC 0x0042aca0 END

// !FUNC 0x0042acb0 BEGIN
// !FUNC 0x0042acb0 END

// !FUNC 0x0042af00 BEGIN
void* __cdecl CDSImageMouse::CreateObject() {
    return new CDSImageMouse;
}
// !FUNC 0x0042af00 END

// !FUNC 0x0042af60 BEGIN
// !FUNC 0x0042af60 END

// !FUNC 0x0042b9a0 BEGIN
void CDSImageMouse::Draw() {
    CDSApp* app = dsApp;
    const int* position = app->mousePosition;
    cursorBounds.SetOrigin(position);
    cursorBounds.SetSize(cursorImage->dimensions);
    const IDSImage::Point& origin = hotspot;
    cursorBounds.Offset(-origin.x, -origin.y);

    if (!savedBackground.GetColorPlane() || savedBackground.dimensions != cursorImage->dimensions) {
        savedBackground.FreeBuffers();
        const IDSImage::Point& size = cursorImage->dimensions;
        savedBackground.CDSImage_Allocate(size.x, size.y, app->GetDisplayFormat(), false,
                                          IDSImage::DefaultColorCount);
    }
    savedBackground.BlitDispatch(0, app->GetBackBuffer(), &cursorBounds, 0);
    app->GetBackBuffer()->BlitDispatch(&cursorBounds, cursorImage, 0, 0);
    app->CDSApp_AddDirtyRect(&cursorBounds);
}
// !FUNC 0x0042b9a0 END

// !FUNC 0x0042ba90 BEGIN
void CDSImageMouse::Erase() {
    CDSApp* app = dsApp;
    app->GetBackBuffer()->BlitDispatch(&cursorBounds, &savedBackground, 0, 0);
    app->CDSApp_AddDirtyRect(&cursorBounds);
}
// !FUNC 0x0042ba90 END

// !FUNC 0x0047c660 BEGIN
ClassRegEntry imageMouseClass(CDSImageMouse::ClassId, &mouseClass, CDSImageMouse::CreateObject);
// !FUNC 0x0047c660 END

// !FUNC 0x0047e5e0 BEGIN
// !FUNC 0x0047e5e0 END
