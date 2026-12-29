#pragma once

#include "CDSView.h"
#include "CDSImage.h"
#include "CGame.h"

class CBulPicture : public CDSView {
    CDSImage::RasterRef surface;
    uint palette[CDSRasterBlit::MaxPaletteEntries];
    uchar playerSlot;
    uchar opacity;

public:
    enum { ClassId = 0x7e8 };
    static ClassRegEntry classInfo;

    CBulPicture() { CGame::ClearTeamPalette(palette); }
    void ApplyPlayerPalette(uchar color);
    virtual void OnEvent(ushort message, uint first, uint second);
    virtual void Render();
    virtual ClassRegEntry* GetObjectClassTable();
    static void* CreateObject();

    CBulPicture(int x, int y, uchar slot, uint resourceId);
};
STATIC_ASSERT(sizeof(CBulPicture) == 0x470);
