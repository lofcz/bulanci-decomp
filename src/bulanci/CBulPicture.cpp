#include "CBulPicture.h"
#include "CDSClassRegistry.h"
#include "CDSApp.h"
#include "CDSBlit.h"
#include <limits.h>

ClassRegEntry CBulPicture::classInfo(ClassId, &CDSView::classInfo, CreateObject);

void CBulPicture::ApplyPlayerPalette(uchar color) {
    CGame::BuildPlayerPalette(palette, color);
    Invalidate(NULL, false);
}

void CBulPicture::OnEvent(ushort message, uint first, uint second) {
    if (message == GameEvent::ColorSelected) {
        if (playerSlot == GameEvent::SelectedPlayer(first))
            ApplyPlayerPalette(GameEvent::SelectedColor(first));
    } else {
        CDSView::OnEvent(message, first, second);
    }
}

void CBulPicture::Render() {
    IDSImage::BlitOptions options;
    options.palette = palette;
    options.flags = IDSImage::BlitOptions::OverridePalette;
    if (opacity != UCHAR_MAX) {
        options.opacity = opacity + (opacity << BlitColor::GreenShift) + (opacity << BlitColor::RedShift);
        options.flags |= IDSImage::BlitOptions::OverrideOpacity;
    }
    dsApp->GetBackBuffer()->BlitDispatch(&screenBounds, surface, NULL, &options);
}

ClassRegEntry* CBulPicture::GetObjectClassTable() {
    return &classInfo;
}

void* CBulPicture::CreateObject() {
    return new CBulPicture;
}

CBulPicture::CBulPicture(int x, int y, uchar slot, uint resourceId) {
    CGame::ClearTeamPalette(palette);
    CDSRect& rect = bounds;
    rect.SetOrigin(x, y);
    CDSObject* resource = dsApp->resources->GetResource(resourceId, NULL);
    surface.AssignResource(resource);
    rect.SetSize(surface->dimensions);
    playerSlot = slot;
    opacity = UCHAR_MAX;
    EnableEvents(CDSEventRecord::Notify);
}
