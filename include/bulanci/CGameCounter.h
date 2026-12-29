#pragma once

#include "CDSView.h"
#include "CDSBitmap.h"

class CGameCounter : public CDSView {
    enum { StartLight = 3, LightCount = 4 };
    enum { Ready, Start };
    CDSImage::RasterRef lightImages[2];
    CDSBitmap* lights[LightCount];
public:
    enum { ClassId = 0x7f9, StepCount = LightCount + 1 };
    explicit CGameCounter(CDSImage::Raster* background);
    virtual void OnEvent(ushort message, uint index, uint data);
    CGameCounter();
    virtual ClassRegEntry* GetObjectClassTable();
    static void* __cdecl CreateObject();
};
STATIC_ASSERT(sizeof(CGameCounter) == 0x80);
