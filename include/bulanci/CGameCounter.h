#pragma once

#include "CDSView.h"
#include "CDSBitmap.h"

class CGameCounter : public CDSView {
    enum { LightCount = 4, StartLight = LightCount - 1 };
    enum LightImage { Ready, Start, ImageCount };
    CDSImage::RasterRef lightImages[ImageCount];
    CDSBitmap* lights[LightCount];

public:
    DS_DECLARE_CLASS(CGameCounter);
    enum { BeforeFirstStep = 0xff, StepCount = LightCount + 1 };
    explicit CGameCounter(CDSImage::Raster* loadingImage);
    virtual void OnEvent(ushort message, uint index, uint data);
    CGameCounter();
};
C_ASSERT(sizeof(CGameCounter) == 0x80);
