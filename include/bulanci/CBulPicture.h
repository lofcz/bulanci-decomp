#ifndef BULANCI_CBULPICTURE_H
#define BULANCI_CBULPICTURE_H

#include "CDSView.h"
#include "CDSImage.h"

class CBulPicture : public CDSView {
    CDSImage::RasterRef surface;
    uint palette[CDSRasterBlit::MaxPaletteEntries];
    uchar team;
    uchar opacity;

    void ResetPalette() {
        for (int i = 0; i < CDSRasterBlit::MaxPaletteEntries; ++i)
            palette[i] = 0xffffffff;
    }

public:
    enum { ClassId = 0x7e8 };

    CBulPicture() { ResetPalette(); }
    // !DECL 0x0040aa70 BEGIN
    void CBulPicture_ApplyTeamPalette(uchar color);
    // !DECL 0x0040aa70 END
    // !DECL 0x0040aaa0 BEGIN
    virtual void OnEvent(ushort message, uint first, uint second);
    // !DECL 0x0040aaa0 END
    // !DECL 0x0040b050 BEGIN
    virtual void Render();
    // !DECL 0x0040b050 END
    // !DECL 0x0040b8b0 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x0040b8b0 END
    // !DECL 0x0040b8c0 BEGIN
    // !DECL 0x0040b8c0 END
    // !DECL 0x0040b8d0 BEGIN
    // !DECL 0x0040b8d0 END
    // !DECL 0x0040b8e0 BEGIN
    // !DECL 0x0040b8e0 END
    // !DECL 0x0040b8f0 BEGIN
    // !DECL 0x0040b8f0 END
    // !DECL 0x0040eb30 BEGIN
    static void* CreateObject();
    // !DECL 0x0040eb30 END
    // !DECL 0x0040ebd0 BEGIN
    // !DECL 0x0040ebd0 END

    // !DECL 0x004101d0 BEGIN
    CBulPicture(int x, int y, uchar teamIndex, uint resourceId);
    // !DECL 0x004101d0 END
};
STATIC_ASSERT(sizeof(CBulPicture) == 0x470);

#endif
