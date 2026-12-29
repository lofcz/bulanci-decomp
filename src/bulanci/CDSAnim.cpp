#include "CDSAnim.h"
#include "CDSClassRegistry.h"
#include "DSRandom.h"

DS_IMPLEMENT_CLASS(CDSAnim, CDSBitmap);
DS_IMPLEMENT_INTERFACE(CDSAnim, IDSAnim, animLink);

void CDSAnim::OnFrameMarker(CDSImage::Raster*, ushort marker) {
    if (marker == ODSImage::EndOfTrack) {
        int count = player.TrackCount();
        SetTrack(DSRandom::Below(count), KeepFlags, NULL);
    }
}

CDSAnim::CDSAnim() {
    BindOwner(this);
}

CDSAnim::CDSAnim(int x, int y, IDSVideoSource* source, int flags) : IDSAnim(source, flags) {
    bounds.SetOrigin(x, y);
    BindOwner(this);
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
