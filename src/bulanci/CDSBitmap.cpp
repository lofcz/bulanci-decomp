#include "CControls.h"
#include "CDSClassRegistry.h"

void CDSBitmap::Render() {
    DrawImage();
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

void* __cdecl CDSBitmap::CreateObject() {
    return new CDSBitmap;
}

ClassRegEntry CDSBitmap::classInfo(ClassId, &CDSView::classInfo, CreateObject);

CDSInterfaceLink CDSBitmap::bitmapLink(&classInfo, &IDSBitmap::interfaceInfo,
    CastClassInterface<CDSBitmap, IDSBitmap>);

CDSObject* CDSBitmap::GetOwner() {
    return this;
}

void CDSBitmap::ReleaseObject() {
    delete this;
}
