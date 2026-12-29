#pragma once

#include "CDSView.h"
#include "CDSBitmap.h"

class CGameCounter : public CDSView {
    enum { LightCount = 4, StartLight = LightCount - 1 };
    enum LightImage { Ready, Start, ImageCount };
    CDSImage::RasterRef lightImages[ImageCount];
    CDSBitmap* lights[LightCount];
public:
    enum { ClassId = 0x7f9 };
    static ClassRegEntry classInfo;
    enum { BeforeFirstStep = 0xff, StepCount = LightCount + 1 };
    explicit CGameCounter(CDSImage::Raster* background);
    virtual void OnEvent(ushort message, uint index, uint data);
    CGameCounter();
    virtual ClassRegEntry* GetObjectClassTable();
    static void* __cdecl CreateObject();
};
STATIC_ASSERT(sizeof(CGameCounter) == 0x80);
