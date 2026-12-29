#pragma once

#include "CDSImage.h"

class ODSImage {
public:
    enum { FirstMarker = 0, EndOfTrack = 0xffff };

    virtual void OnDirty(CDSImage::Raster* image, const RECT* areas, uint count) = 0;
    virtual void OnMove(CDSImage::Raster*, const CDSImage::Point*) {}
    virtual void OnTrackSwitch(IDSImage* image, IDSImage* replacement) = 0;
    virtual void OnRegions(CDSImage::Raster*, int, const CDSImage::Region*) {}
    virtual void OnFrameMarker(CDSImage::Raster*, ushort) {}
};
STATIC_ASSERT(sizeof(ODSImage) == 4);
