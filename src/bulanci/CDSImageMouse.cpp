#include "CDSImageMouse.h"
#include "CDSClassRegistry.h"
#include "CDSApp.h"

ClassRegEntry* CDSImageMouse::GetObjectClassTable() {
    return &imageMouseClass;
}

void* __cdecl CDSImageMouse::CreateObject() {
    return new CDSImageMouse;
}

void CDSImageMouse::Draw() {
    CDSApp* app = dsApp;
    const int* position = app->GetMousePosition();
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

void CDSImageMouse::Erase() {
    CDSApp* app = dsApp;
    app->GetBackBuffer()->BlitDispatch(&cursorBounds, &savedBackground, 0, 0);
    app->CDSApp_AddDirtyRect(&cursorBounds);
}

ClassRegEntry imageMouseClass(CDSImageMouse::ClassId, &mouseClass, CDSImageMouse::CreateObject);
