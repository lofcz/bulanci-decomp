#pragma once

#include "CDSView.h"
#include "CDSImage.h"

class CShotCounter : public CDSView {
    enum Image { Background, ReloadBar, AmmoIcon, Detonator, ImageCount };
    CDSImage::RasterRef images[ImageCount];
    uchar amount;
    uchar limit;
    bool reloading;
public:
    enum { ClassId = 0x7f4 };
    static ClassRegEntry classInfo;

    CShotCounter(int x, int y);
    void SetAmmo(CDSImage::Raster* icon, uchar count, uchar capacity);
    static void* CreateObject();
    void SetEmptyAmmo(uchar count, uchar capacity);
    virtual void Render();
    CShotCounter();
    virtual ClassRegEntry* GetObjectClassTable();
};

STATIC_ASSERT(sizeof(CShotCounter) == 0x7c);
