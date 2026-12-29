#ifndef _C_COLOR_SWITCH
#define _C_COLOR_SWITCH

#include "CDSView.h"
#include "CDSImage.h"

class CColorSwitch : public CDSView {
    enum {
        ColorStripImage = 0x10014, SwatchWidth = 6, Gap = 1, Border = 1,
        SwatchStep = SwatchWidth + Gap, NoSelection = 0xff
    };

    uchar selected;
    CGame* game;
    CDSImage::RasterRef colorStrip;

public:
    enum { ClassId = 0x805 };

    CColorSwitch();
    uchar Selected() const { return selected; }
    virtual uint GetViewDataSize();
    virtual void SaveViewData(void* data);

    // !DECL 0x0040aa10 BEGIN
    virtual void OnEvent(ushort message, uint first, uint second);
    // !DECL 0x0040aa10 END
    // !DECL 0x0040aa40 BEGIN
    void CColorSwitch_SetSelected(uchar value);
    // !DECL 0x0040aa40 END
    // !DECL 0x0040aa60 BEGIN
    virtual void LoadViewData(const void* data);
    // !DECL 0x0040aa60 END
    // !DECL 0x0040b950 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x0040b950 END
    // !DECL 0x0040b960 BEGIN
    // !DECL 0x0040b960 END
    // !DECL 0x0040b970 BEGIN
    // !DECL 0x0040b970 END
    // !DECL 0x0040b980 BEGIN
    // !DECL 0x0040b980 END
    // !DECL 0x0040b990 BEGIN
    // !DECL 0x0040b990 END
    // !DECL 0x0040ccd0 BEGIN
    virtual void Render();
    // !DECL 0x0040ccd0 END
    // !DECL 0x0040ce00 BEGIN
    virtual void OnMouseDown(const int* point, ushort buttons);
    // !DECL 0x0040ce00 END
    // !DECL 0x0040ebf0 BEGIN
    static void* __cdecl Create();
    // !DECL 0x0040ebf0 END
    // !DECL 0x0040ec80 BEGIN
    // !DECL 0x0040ec80 END
    // !DECL 0x004100d0 BEGIN
    CColorSwitch(int x, int y, CGame* owner);
    // !DECL 0x004100d0 END
};
STATIC_ASSERT(sizeof(CColorSwitch) == 0x74);

#endif
