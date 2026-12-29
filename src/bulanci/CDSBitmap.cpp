#include "CControls.h"
#include "CDSClassRegistry.h"
#include "CDSApp.h"
#include <string.h>

CDSClassRegistry* IDSBitmap::GetInterfaceTypeInfo() {
    return &interfaceInfo;
}

void CDSBitmap::Render() {
    DrawImage();
}

IDSBitmap::IDSBitmap(CDSImage::Raster* source) : imageOwner(NULL) {
    SetImage(source);
}

CDSBitmap::CDSBitmap() {
    SetOwner(this);
}

ClassRegEntry* CDSBitmap::GetObjectClassTable() {
    return &classInfo;
}

CDSBitmap::CDSBitmap(int x, int y, CDSImage::Raster* source) : IDSBitmap(source) {
    bounds.SetOrigin(x, y);
    SetOwner(this);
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

void IDSBitmap::SetPalette(const uint* palette) {
    memcpy(image->GetPaletteEntries(), palette, CDSRasterBlit::MaxPaletteEntries * sizeof(*palette));
    if (imageOwner)
        imageOwner->Invalidate(NULL, false);
}

void IDSBitmap::SetOwner(CDSView* owner) {
    if (owner) {
        imageOwner = owner;
        if (image)
            imageOwner->SetSize(image->dimensions.x, image->dimensions.y);
    }
}

void IDSBitmap::DrawImage() {
    if (image && imageOwner) {
        IDSImage* destination = dsApp->GetBackBuffer();
        destination->BlitDispatch(&imageOwner->screenBounds, image, NULL, NULL);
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

void IDSBitmap::OnTrackSwitch(IDSImage*, IDSImage* replacement) {
    SetImage(replacement);
}

IDSBitmap::~IDSBitmap() {
    imageOwner = NULL;
    SetImage(NULL);
}

void* __cdecl CDSBitmap::CreateObject() {
    return new CDSBitmap;
}

ClassRegEntry CDSBitmap::classInfo(ClassId, &CDSView::classInfo, CreateObject);

CDSInterfaceLink dsBitmapInterfaceLink(&CDSBitmap::classInfo, &IDSBitmap::interfaceInfo,
    CastClassInterface<CDSBitmap, IDSBitmap>);

CDSObject* CDSBitmap::GetOwner() {
    return this;
}

void CDSBitmap::ReleaseObject() {
    delete this;
}
