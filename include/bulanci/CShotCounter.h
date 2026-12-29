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
    DS_DECLARE_CLASS(CShotCounter);

    CShotCounter(int x, int y);
    void SetAmmo(CDSImage::Raster* icon, uchar count, uchar capacity);
    void SetEmptyAmmo(uchar count, uchar capacity);
    virtual void Render();
    CShotCounter();
};

C_ASSERT(sizeof(CShotCounter) == 0x7c);
