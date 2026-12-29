#ifndef _O_D_S_IMAGE
#define _O_D_S_IMAGE

#include "CDSImage.h"

class ODSImage : public CDSImage::Subscriber {
public:
    // !DECL 0x00416770 BEGIN
    // 416770, shared default for observers that ignore movement.
    virtual void OnMove(CDSImage::Raster*, const CDSImage::Point*) {}
    // !DECL 0x00416770 END
    virtual void OnRegions(CDSImage::Raster*, int, const CDSImage::Region*) {}
    virtual void OnFrameTime(CDSImage::Raster*, uint) {}
};
STATIC_ASSERT(sizeof(ODSImage) == 4);

#endif
