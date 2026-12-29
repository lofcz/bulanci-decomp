#include "CBulPicture.h"
#include "CDSClassRegistry.h"
#include "CGame.h"
#include "CDSApp.h"

ClassRegEntry bulPictureClass(CBulPicture::ClassId, &viewClass, CBulPicture::CreateObject);

void CBulPicture::CBulPicture_ApplyTeamPalette(uchar color) {
    CGame::BuildTeamPaletteLut(palette, color);
    Invalidate(NULL, false);
}

void CBulPicture::OnEvent(ushort message, uint first, uint second) {
    if (message == GameEvent::ColorSelected) {
        if (team == static_cast<uchar>(first))
            CBulPicture_ApplyTeamPalette(static_cast<uchar>(first >> 8));
    } else {
        CDSView::OnEvent(message, first, second);
    }
}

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

ClassRegEntry* CBulPicture::GetObjectClassTable() {
    return &bulPictureClass;
}

void* CBulPicture::CreateObject() {
    return new CBulPicture;
}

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
