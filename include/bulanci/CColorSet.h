#ifndef _C_COLOR_SET
#define _C_COLOR_SET

#include "CDSView.h"
#include "CDSImage.h"

class CColorSet : public CDSView {
    enum {
        Columns = 4, Rows = 2, ColorCount = Columns * Rows, NoColor = 0xff,
        CellWidth = 20, CellHeight = 15, Border = 1, Spacing = 3,
        PaletteImage = 0x10013
    };

    uchar colorIndex;
    uchar player;
    CDSImage::RasterRef palette;
    CColorSet() {}

public:
    enum { ClassId = 0x7e6 };

    virtual uint GetViewDataSize();
    virtual void SaveViewData(void* data);

    // !DECL 0x0040aed0 BEGIN
    virtual void Render();
    // !DECL 0x0040aed0 END
    // !DECL 0x0040b780 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x0040b780 END
    // !DECL 0x0040b790 BEGIN
    // !DECL 0x0040b790 END
    // !DECL 0x0040b7a0 BEGIN
    // !DECL 0x0040b7a0 END
    // !DECL 0x0040b7b0 BEGIN
    // !DECL 0x0040b7b0 END
    // !DECL 0x0040b7c0 BEGIN
    // !DECL 0x0040b7c0 END
    // !DECL 0x0040cc60 BEGIN
    void SetColorIndex(uchar index);
    // !DECL 0x0040cc60 END
    // !DECL 0x0040ccc0 BEGIN
    virtual void LoadViewData(const void* data);
    // !DECL 0x0040ccc0 END
    // !DECL 0x0040e9f0 BEGIN
    static void* __cdecl Create();
    // !DECL 0x0040e9f0 END
    // !DECL 0x0040ea80 BEGIN
    // !DECL 0x0040ea80 END
    // !DECL 0x0040f580 BEGIN
    virtual void OnMouseDown(const int* point, ushort buttons);
    // !DECL 0x0040f580 END

    // !DECL 0x0040ffd0 BEGIN
    CColorSet(int x, int y, uchar playerIndex);
    // !DECL 0x0040ffd0 END
};

STATIC_ASSERT(sizeof(CColorSet) == 0x70);

#endif
