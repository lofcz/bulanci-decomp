#pragma once

#include "CDSView.h"
#include "CDSImage.h"

class CGame;

class CColorSwitch : public CDSView {
    enum {
        SwatchWidth = 6, Gap = 1, Border = 1,
        SwatchStep = SwatchWidth + Gap, NoSelection = 0xff
    };

    uchar selected;
    CGame* game;
    CDSImage::RasterRef colorStrip;
public:
    enum { ClassId = 0x805 };
    static ClassRegEntry classInfo;

    CColorSwitch();
    uchar Selected() const { return selected; }
    virtual uint GetViewDataSize();
    virtual void SaveViewData(void* data);

    virtual void OnEvent(ushort message, uint first, uint second);
    void SetSelected(uchar value);
    virtual void LoadViewData(const void* data);
    virtual ClassRegEntry* GetObjectClassTable();
    virtual void Render();
    virtual void OnMouseDown(const IDSImage::Point* point, ushort buttons);
    static void* __cdecl CreateObject();
    CColorSwitch(int x, int y, CGame* owner);
};
STATIC_ASSERT(sizeof(CColorSwitch) == 0x74);
