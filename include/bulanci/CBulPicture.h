#pragma once

#include "CDSView.h"
#include "CDSImage.h"
#include "CGame.h"

class CBulPicture : public CDSView {
    CDSImage::RasterRef surface;
    uint palette[CDSRasterBlit::MaxPaletteEntries];
    uchar team;
    uchar opacity;

public:
    enum { ClassId = 0x7e8 };

    CBulPicture() { CGame::ClearTeamPalette(palette); }
    void CBulPicture_ApplyTeamPalette(uchar color);
    virtual void OnEvent(ushort message, uint first, uint second);
    virtual void Render();
    virtual ClassRegEntry* GetObjectClassTable();
    static void* CreateObject();

    CBulPicture(int x, int y, uchar teamIndex, uint resourceId);
};
STATIC_ASSERT(sizeof(CBulPicture) == 0x470);
