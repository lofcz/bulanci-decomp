#ifndef _O_D_S_IMAGE
#define _O_D_S_IMAGE

#include "CDSImage.h"

class ODSImage : public CDSImage::Subscriber {
public:
    virtual void OnMove(CDSImage::Raster*, const CDSImage::Point*) {}
    virtual void OnRegions(CDSImage::Raster*, int, const CDSImage::Region*) {}
    virtual void OnFrameTime(CDSImage::Raster*, uint) {}
	// !DECL 0x00418ef0 BEGIN
	/* 418EF0 */ uint* ODSImage_FactoryCtor(uint* param_1, int param_2);
	// !DECL 0x00418ef0 END
};
STATIC_ASSERT(sizeof(ODSImage) == 4);

#endif
