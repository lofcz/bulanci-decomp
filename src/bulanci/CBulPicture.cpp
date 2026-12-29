#include "CBulPicture.h"
#include "CDSClassRegistry.h"
#include "CDSApp.h"

ClassRegEntry bulPictureClass(CBulPicture::ClassId, &viewClass, CBulPicture::CreateObject);

void CBulPicture::ApplyPlayerPalette(uchar color) {
    CGame::BuildPlayerPalette(palette, color);
    Invalidate(NULL, false);
}

void CBulPicture::OnEvent(ushort message, uint first, uint second) {
    if (message == GameEvent::ColorSelected) {
        if (team == GameEvent::SelectedPlayer(first))
            ApplyPlayerPalette(GameEvent::SelectedColor(first));
    } else {
        CDSView::OnEvent(message, first, second);
    }
}

void CBulPicture::Render() {
    IDSImage::BlitOptions options;
    options.palette = palette;
    options.flags = IDSImage::BlitOptions::OverridePalette;
    if (opacity != 255) {
        options.opacity = opacity + (opacity << 8) + (opacity << 16);
        options.flags |= IDSImage::BlitOptions::OverrideOpacity;
    }
    dsApp->GetBackBuffer()->BlitDispatch(&screenBounds, surface, NULL, &options);
}

ClassRegEntry* CBulPicture::GetObjectClassTable() {
    return &bulPictureClass;
}

void* CBulPicture::CreateObject() {
    return new CBulPicture;
}

CBulPicture::CBulPicture(int x, int y, uchar teamIndex, uint resourceId) {
    CGame::ClearTeamPalette(palette);
    CDSRect& rect = bounds;
    rect.SetOrigin(x, y);
    CDSObject* resource = dsApp->resources->GetResource(resourceId, NULL);
    surface.AssignResource(resource);
    rect.SetSize(surface->dimensions);
    team = teamIndex;
    opacity = 255;
    EnableEvents(CDSEventRecord::Notify);
}
