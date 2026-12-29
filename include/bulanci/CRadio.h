#pragma once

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
    static void* CreateObject();

    void SetItemEnabled(int index, bool enabled);
    virtual void OnMouseDown(const int* point, ushort buttons);
    virtual uint GetViewDataSize();
    virtual void OnMouseLeave(const int* point);
    virtual void Render();
    void SetSelected(uchar index);
    virtual void LoadViewData(const void* data);
    virtual void OnMouseUp(const int* point, ushort buttons);
    CRadio();
    virtual ClassRegEntry* GetObjectClassTable();
    virtual ~CRadio();
    explicit CRadio(CDSImage::Point location);
    virtual void SaveViewData(void* data);

    void AddOption(CDsString label, uint flags);

    uchar HitTestRowAtPoint(const int* point);
    void UpdateHover(const int* point);
    virtual void OnMouseMove(const int* point);
    virtual void OnMouseEnter(const int* point);
};

STATIC_ASSERT(sizeof(CRadio) == 0xa8);
