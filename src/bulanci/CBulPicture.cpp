#include "CBulPicture.h"
#include "CDSClassRegistry.h"
#include "CGame.h"
#include "CDSApp.h"

// !FUNC 0x0047b6e0 BEGIN
ClassRegEntry bulPictureClass(CBulPicture::ClassId, &viewClass, CBulPicture::CreateObject);
// !FUNC 0x0047b6e0 END

// !FUNC 0x0047e090 BEGIN
// !FUNC 0x0047e090 END

// !FUNC 0x0040aa70 BEGIN
void CBulPicture::CBulPicture_ApplyTeamPalette(uchar color) {
    CGame::BuildTeamPaletteLut(palette, color);
    Invalidate(NULL, false);
}
// !FUNC 0x0040aa70 END

// !FUNC 0x0040aaa0 BEGIN
void CBulPicture::OnEvent(ushort message, uint first, uint second) {
    if (message == GameEvent::ColorSelected) {
        if (team == static_cast<uchar>(first))
            CBulPicture_ApplyTeamPalette(static_cast<uchar>(first >> 8));
    } else {
        CDSView::OnEvent(message, first, second);
    }
}
// !FUNC 0x0040aaa0 END

// !FUNC 0x0040b050 BEGIN
void CBulPicture::Render() {
    enum { Alpha = 4, Palette = 8 };
    uint options[5];
    options[4] = reinterpret_cast<uint>(palette);
    options[0] = Palette;
    if (opacity != 255) {
        options[1] = opacity + (opacity << 8) + (opacity << 16);
        options[0] |= Alpha;
    }
    dsApp->GetBackBuffer()->BlitDispatch(&screenBounds, surface, NULL, options);
}
// !FUNC 0x0040b050 END

// !FUNC 0x0040b8b0 BEGIN
ClassRegEntry* CBulPicture::GetObjectClassTable() {
    return &bulPictureClass;
}
// !FUNC 0x0040b8b0 END

// !FUNC 0x0040b8c0 BEGIN
// !FUNC 0x0040b8c0 END

// !FUNC 0x0040b8d0 BEGIN
// !FUNC 0x0040b8d0 END

// !FUNC 0x0040b8e0 BEGIN
// !FUNC 0x0040b8e0 END

// !FUNC 0x0040b8f0 BEGIN
// !FUNC 0x0040b8f0 END

// !FUNC 0x0040eb30 BEGIN
void* CBulPicture::CreateObject() {
    return new CBulPicture;
}
// !FUNC 0x0040eb30 END

// !FUNC 0x0040ebd0 BEGIN
// !FUNC 0x0040ebd0 END

// !FUNC 0x004101d0 BEGIN
CBulPicture::CBulPicture(int x, int y, uchar teamIndex, uint resourceId) {
    ResetPalette();
    CDSRect& rect = bounds;
    rect.SetOrigin(x, y);
    CDSObject* resource = dsApp->resources->GetResource(resourceId, NULL);
    surface.AssignResource(resource);
    const CDSImage::Point& size = surface->dimensions;
    const long right = rect.left + size.x;
    const long bottom = rect.top + size.y;
    rect.SetCorner(right, bottom);
    team = teamIndex;
    opacity = 255;
    EnableEvents(CDSEventRecord::Notify);
}
// !FUNC 0x004101d0 END
