#ifndef _C_RADIO
#define _C_RADIO

#include "CDSView.h"
#include "CStaticText.h"
#include "CDynPtrArray.h"

class CRadio : public CDSView {
    enum ImageState { Unchecked, UncheckedHover, Checked, CheckedHover, PressedImage, ImageCount };
    enum { NoOption = 0xff, RowGap = 2 };

    struct Option {
        enum { Disabled = 1 };
        CDsString label;
        uint flags;
    };
    uchar selected;
    uchar pressed;
    uchar hovered;
    bool tracking;
    CDynPtrArray choices;
    CStaticText::FontReference font;
    CStaticText::TextStyle style;
    CDSImage::RasterRef images[ImageCount];

    Option* OptionAt(int index) const { return static_cast<Option*>(choices.entries[index]); }

    static bool Contains(const RECT& bounds, int x, int y) {
        return bounds.left <= x && bounds.top <= y &&
               bounds.right > x && bounds.bottom > y;
    }

public:
    enum { ClassId = 0x7d6, LabelGap = 11 };

    uchar GetSelected() const { return selected; }
    // !DECL 0x00407ec0 BEGIN
    static void* CreateObject();
    // !DECL 0x00407ec0 END

    // !DECL 0x00403d20 BEGIN
    void SetItemEnabled(int index, bool enabled);
    // !DECL 0x00403d20 END
    // !DECL 0x00402fb0 BEGIN
    virtual void OnMouseDown(const int* point, ushort buttons);
    // !DECL 0x00402fb0 END
    // !DECL 0x00403010 BEGIN
    virtual uint GetViewDataSize();
    // !DECL 0x00403010 END
    // !DECL 0x00403020 BEGIN
    virtual void OnMouseLeave(const int* point);
    // !DECL 0x00403020 END
    // !DECL 0x00403ac0 BEGIN
    virtual void Render();
    // !DECL 0x00403ac0 END
    // !DECL 0x00403cc0 BEGIN
    void SetSelected(uchar index);
    // !DECL 0x00403cc0 END
    // !DECL 0x00403d10 BEGIN
    virtual void LoadViewData(const void* data);
    // !DECL 0x00403d10 END
    // !DECL 0x00405240 BEGIN
    virtual void OnMouseUp(const int* point, ushort buttons);
    // !DECL 0x00405240 END
    // !DECL 0x00407300 BEGIN
    CRadio();
    // !DECL 0x00407300 END
    // !DECL 0x004073a0 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x004073a0 END
    // !DECL 0x004073b0 BEGIN
    // !DECL 0x004073b0 END
    // !DECL 0x004073c0 BEGIN
    // !DECL 0x004073c0 END
    // !DECL 0x004073d0 BEGIN
    // !DECL 0x004073d0 END
    // !DECL 0x00407500 BEGIN
    virtual ~CRadio();
    // !DECL 0x00407500 END
    // !DECL 0x00407f30 BEGIN
    // !DECL 0x00407f30 END
    // !DECL 0x00408540 BEGIN
    explicit CRadio(CDSImage::Point location);
    // !DECL 0x00408540 END
    // !DECL 0x0040aa00 BEGIN
    virtual void SaveViewData(void* data);
    // !DECL 0x0040aa00 END

    // !DECL 0x004075f0 BEGIN
    void AddOption(CDsString label, uint flags);
    // !DECL 0x004075f0 END

    // !DECL 0x00405280 BEGIN
    uchar HitTestRowAtPoint(const int* point);
    // !DECL 0x00405280 END
    // !DECL 0x00406a20 BEGIN
    void UpdateHover(const int* point);
    // !DECL 0x00406a20 END
    // !DECL 0x00407700 BEGIN
    virtual void OnMouseMove(const int* point);
    virtual void OnMouseEnter(const int* point);
    // !DECL 0x00407700 END
};

STATIC_ASSERT(sizeof(CRadio) == 0xa8);
#endif
