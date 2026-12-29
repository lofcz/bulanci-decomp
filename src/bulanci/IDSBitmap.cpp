#include "IDSBitmap.h"
#include "CDSClassRegistry.h"
#include "CDSApp.h"
#include <string.h>

CDSClassRegistry IDSBitmap::interfaceInfo(InterfaceId);

CDSClassRegistry* IDSBitmap::GetInterfaceTypeInfo() {
    return &interfaceInfo;
}

IDSBitmap::IDSBitmap(CDSImage::Raster* source) : imageOwner(NULL) {
    SetImage(source);
}

IDSBitmap::~IDSBitmap() {
    imageOwner = NULL;
    SetImage(NULL);
}

void IDSBitmap::SetOwner(CDSView* owner) {
    if (owner) {
        imageOwner = owner;
        if (image)
            imageOwner->SetSize(image->dimensions.x, image->dimensions.y);
    }
}

void IDSBitmap::SetImage(CDSImage::Raster* source) {
    bool sameSize = false;
    if (image) {
        if (source && source->dimensions.x == image->dimensions.x &&
            source->dimensions.y == image->dimensions.y)
            sameSize = true;
        image->Unsubscribe(this);
        image = NULL;
    }
    if (source) {
        source->AddRef();
        image = source;
        image->Subscribe(this);
        if (imageOwner) {
            const IDSImage::Point& size = image->dimensions;
            imageOwner->SetSize(size.x, size.y);
        }
    }
    if (imageOwner && sameSize)
        imageOwner->Invalidate(NULL, false);
}

void IDSBitmap::SetPalette(const uint* palette) {
    memcpy(image->GetPaletteEntries(), palette, CDSRasterBlit::MaxPaletteEntries * sizeof(*palette));
    if (imageOwner)
        imageOwner->Invalidate(NULL, false);
}

void IDSBitmap::DrawImage() {
    if (image && imageOwner) {
        IDSImage* destination = dsApp->GetBackBuffer();
        destination->BlitDispatch(&imageOwner->screenBounds, image, NULL, NULL);
    }
}

void IDSBitmap::OnDirty(CDSImage::Raster*, const RECT* areas, uint count) {
    if (imageOwner) {
        while (count)
            imageOwner->Invalidate(&areas[--count], false);
    }
}

void IDSBitmap::OnMove(CDSImage::Raster*, const CDSImage::Point* delta) {
    if (imageOwner)
        imageOwner->OffsetRectAndAdapt(delta->x, delta->y);
}

void IDSBitmap::OnTrackSwitch(IDSImage*, IDSImage* replacement) {
    SetImage(replacement);
}
