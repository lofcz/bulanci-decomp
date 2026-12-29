#ifndef _O_D_S_IMAGE
#define _O_D_S_IMAGE

#include "CDSImage.h"

class ODSImage {
public:
    enum { EndOfTrack = 0xffff };

    virtual void OnDirty(CDSImage::Raster* image, const RECT* areas, uint count) = 0;
    // !DECL 0x00416770 BEGIN
    virtual void OnMove(CDSImage::Raster*, const CDSImage::Point*) {}
    // !DECL 0x00416770 END
    virtual void OnTrackSwitch(IDSImage* image, IDSImage* replacement) = 0;
    virtual void OnRegions(CDSImage::Raster*, int, const CDSImage::Region*) {}
    virtual void OnFrameTime(CDSImage::Raster*, ushort) {}
};
STATIC_ASSERT(sizeof(ODSImage) == 4);

#endif
