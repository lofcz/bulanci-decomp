#include "CControls.h"
#include "CDSClassRegistry.h"

void CDSBitmap::Render() {
    DrawImage();
}

CDSBitmap::CDSBitmap() {
    SetOwner(this);
}

CDSBitmap::CDSBitmap(int x, int y, CDSImage::Raster* source) : IDSBitmap(source) {
    bounds.SetOrigin(x, y);
    SetOwner(this);
}

DS_IMPLEMENT_CLASS(CDSBitmap, CDSView);
DS_IMPLEMENT_INTERFACE(CDSBitmap, IDSBitmap, bitmapLink);

CDSObject* CDSBitmap::GetOwner() {
    return this;
}

void CDSBitmap::ReleaseObject() {
    delete this;
}
