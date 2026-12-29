#pragma once

#include "CDSView.h"
#include "CDSImage.h"
#include "PlayerColor.h"

class CColorSet : public CDSView {
    enum {
        Columns = 4, Rows = 2, ColorCount = PlayerColor::Count, NoColor = 0xff,
        CellWidth = 20, CellHeight = 15, Border = 1, Spacing = 3
    };
    C_ASSERT(ColorCount == Columns * Rows);

    uchar colorIndex;
    uchar player;
    CDSImage::RasterRef palette;
    CColorSet() {}

public:
    enum { ClassId = 0x7e6 };
    static ClassRegEntry classInfo;

    virtual uint GetViewDataSize();
    virtual void SaveViewData(void* data);

    virtual void Render();
    virtual ClassRegEntry* GetObjectClassTable();
    void SetColorIndex(uchar index);
    virtual void LoadViewData(const void* data);
    static void* __cdecl CreateObject();
    virtual void OnMouseDown(const IDSImage::Point* point, ushort buttons);

    CColorSet(int x, int y, uchar playerIndex);
};

C_ASSERT(sizeof(CColorSet) == 0x70);
