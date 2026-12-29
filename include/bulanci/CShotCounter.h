#ifndef BULANCI_CSHOTCOUNTER_H
#define BULANCI_CSHOTCOUNTER_H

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

    // !DECL 0x00427e30 BEGIN
    CShotCounter(int x, int y);
    // !DECL 0x00427e30 END
    // !DECL 0x00427c30 BEGIN
    void SetAmmo(CDSImage::Raster* icon, uchar count, uchar capacity);
    // !DECL 0x00427c30 END
    // !DECL 0x004279f0 BEGIN
    static void* CreateObject();
    // !DECL 0x004279f0 END
    // !DECL 0x00426d70 BEGIN
    void SetEmptyAmmo(uchar count, uchar capacity);
    // !DECL 0x00426d70 END
    // !DECL 0x00426e10 BEGIN
    virtual void Render();
    // !DECL 0x00426e10 END
    // !DECL 0x00427210 BEGIN
    CShotCounter();
    // !DECL 0x00427210 END
    // !DECL 0x00427290 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x00427290 END
    // !DECL 0x004272a0 BEGIN
    // !DECL 0x004272a0 END
    // !DECL 0x004272b0 BEGIN
    // !DECL 0x004272b0 END
    // !DECL 0x004272d0 BEGIN
    // !DECL 0x004272d0 END
    // !DECL 0x00427a60 BEGIN
    // !DECL 0x00427a60 END
    // !DECL 0x004272c0 BEGIN
    // !DECL 0x004272c0 END
};

STATIC_ASSERT(sizeof(CShotCounter) == 0x7c);
#endif
