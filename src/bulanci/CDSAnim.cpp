#include "CDSAnim.h"
#include "CDSClassRegistry.h"
#include <stdlib.h>

ClassRegEntry CDSAnim::classInfo(ClassId, &CDSBitmap::classInfo, CreateObject);

CDSInterfaceLink CDSAnim::animLink(&classInfo, &IDSAnim::interfaceInfo,
    CastClassInterface<CDSAnim, IDSAnim>);

void CDSAnim::OnFrameMarker(CDSImage::Raster*, ushort marker) {
    if (marker == ODSImage::EndOfTrack) {
        int count = player.TrackCount();
        SetTrack(rand() * count / (RAND_MAX + 1), KeepFlags, NULL);
    }
}

CDSAnim::CDSAnim() {
    BindOwner(this);
}

ClassRegEntry* CDSAnim::GetObjectClassTable() {
    return &classInfo;
}

CDSAnim::CDSAnim(int x, int y, IDSVideoSource* source, int flags)
    : IDSAnim(source, flags) {
    bounds.SetOrigin(x, y);
    BindOwner(this);
}

void* CDSAnim::CreateObject() {
    return new CDSAnim;
}

CDSObject* CDSAnim::GetOwner() {
    return this;
}

void CDSAnim::ReleaseObject() {
    delete this;
}

void CDSAnim::OnShow(bool shown) {
    CDSView::OnShow(shown);
    IDSAnim::OnShow(shown);
}
