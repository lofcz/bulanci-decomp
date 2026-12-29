#include "CDSBitmap.h"

// !PROLOGUE BEGIN
#include "CDSClassRegistry.h"
#include "CDSApp.h"
#include <string.h>
// !PROLOGUE END

// !FUNC 0x0040a7d0 BEGIN
// !FUNC 0x0040a7d0 END

// !FUNC 0x0040b820 BEGIN
CDSClassRegistry* IDSBitmap::GetInterfaceTypeInfo() {
    return &DAT_004b82fc;
}
// !FUNC 0x0040b820 END

// !FUNC 0x0040b840 BEGIN
void CDSBitmap::Render() {
    DrawImage();
}
// !FUNC 0x0040b840 END

// !FUNC 0x00418c00 BEGIN
IDSBitmap::IDSBitmap(CDSImage::Raster* source) : imageOwner(NULL) {
    SetImage(source);
}
// !FUNC 0x00418c00 END

// !FUNC 0x004228f0 BEGIN
CDSBitmap::CDSBitmap() {
    SetOwner(this);
}
// !FUNC 0x004228f0 END

// !FUNC 0x00422980 BEGIN
ClassRegEntry* CDSBitmap::GetObjectClassTable() {
    return &DAT_004b830c;
}
// !FUNC 0x00422980 END

// !FUNC 0x00422990 BEGIN
// !FUNC 0x00422990 END

// !FUNC 0x004274c0 BEGIN
// !FUNC 0x004274c0 END

// !FUNC 0x004274d0 BEGIN
// !FUNC 0x004274d0 END

// !FUNC 0x004274e0 BEGIN
// !FUNC 0x004274e0 END

// !FUNC 0x004274f0 BEGIN
// !FUNC 0x004274f0 END

// !FUNC 0x004393d0 BEGIN
CDSBitmap::CDSBitmap(int x, int y, CDSImage::Raster* source) : IDSBitmap(source) {
    bounds.SetOrigin(x, y);
    SetOwner(this);
}
// !FUNC 0x004393d0 END

// !FUNC 0x00438f20 BEGIN
void IDSBitmap::OnDirty(CDSImage::Raster*, const RECT* areas, uint count) {
    if (imageOwner) {
        while (count)
            imageOwner->Invalidate(&areas[--count], false);
    }
}
// !FUNC 0x00438f20 END

// !FUNC 0x00438f60 BEGIN
void IDSBitmap::OnMove(CDSImage::Raster*, const CDSImage::Point* delta) {
    if (imageOwner)
        imageOwner->OffsetRectAndAdapt(delta->x, delta->y);
}
// !FUNC 0x00438f60 END

// !FUNC 0x00439010 BEGIN
void IDSBitmap::SetPalette(const uint* palette) {
    memcpy(image->GetPaletteBuffer(), palette, CDSRasterBlit::MaxPaletteEntries * sizeof(*palette));
    if (imageOwner)
        imageOwner->Invalidate(NULL, false);
}
// !FUNC 0x00439010 END

// !FUNC 0x00439050 BEGIN
void IDSBitmap::SetOwner(CDSView* owner) {
    if (owner) {
        imageOwner = owner;
        if (image)
            imageOwner->SetSize(image->dimensions.x, image->dimensions.y);
    }
}
// !FUNC 0x00439050 END

// !FUNC 0x00439080 BEGIN
void IDSBitmap::DrawImage() {
    if (image && imageOwner) {
        IDSImage* destination = static_cast<CDSApp*>(DAT_004b3b88)->GetBackBuffer();
        destination->BlitDispatch(&imageOwner->screenBounds, image, NULL, NULL);
    }
}
// !FUNC 0x00439080 END

// !FUNC 0x00439100 BEGIN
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
// !FUNC 0x00439100 END

// !FUNC 0x004391d0 BEGIN
void IDSBitmap::OnTrackSwitch(IDSImage*, IDSImage* replacement) {
    SetImage(replacement);
}
// !FUNC 0x004391d0 END

// !FUNC 0x004392e0 BEGIN
IDSBitmap::~IDSBitmap() {
    imageOwner = NULL;
    SetImage(NULL);
}
// !FUNC 0x004392e0 END

// !FUNC 0x00439610 BEGIN
void* __cdecl CDSBitmap::CreateObject() {
    return new CDSBitmap;
}
// !FUNC 0x00439610 END

// !FUNC 0x0047d690 BEGIN
ClassRegEntry DAT_004b830c(CDSBitmap::ClassId, &DAT_004b3bac, CDSBitmap::CreateObject);
// !FUNC 0x0047d690 END

// !FUNC 0x0047ebc0 BEGIN
// !FUNC 0x0047ebc0 END

// !FUNC 0x0047d6c0 BEGIN
CDSInterfaceLink dsBitmapInterfaceLink(&DAT_004b830c, &DAT_004b82fc,
    CastClassInterface<CDSBitmap, IDSBitmap>);
// !FUNC 0x0047d6c0 END

// !FUNC 0x0047ebd0 BEGIN
// !FUNC 0x0047ebd0 END

CDSObject* CDSBitmap::GetOwner() {
    return this;
}

void CDSBitmap::ReleaseObject() {
    delete this;
}
