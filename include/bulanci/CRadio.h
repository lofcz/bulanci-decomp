#pragma once

#include "CDSView.h"
#include "CStaticText.h"
#include "CDynPtrArray.h"

class CRadio : public CDSView {
    enum ImageState { Unchecked, UncheckedHover, Checked, CheckedHover, PressedImage, ImageCount };
    enum { NoOption = 0xff, RowGap = 2, LabelGap = 11 };

    static uint imageKeys[ImageCount];
    static uint fontKey;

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

    Option* OptionAt(int index) const { return choices.Get<Option>(index); }

    static void SetIconRect(RECT& area, const RECT& bounds, int side) {
        area.left = bounds.left;
        area.top = bounds.top;
        area.right = area.left + side;
        area.bottom = area.top + side;
    }

    static void SetLabelRect(RECT& area, int width, int side, const RECT& bounds) {
        area.top = bounds.top;
        area.left = bounds.left + LabelGap + side;
        area.right = area.left + width - side - LabelGap;
        area.bottom = bounds.top + side;
    }

    static bool Contains(const RECT& bounds, int x, int y) {
        return bounds.left <= x && bounds.top <= y && bounds.right > x && bounds.bottom > y;
    }

public:
    DS_DECLARE_CLASS(0x7d6);

    uchar GetSelected() const { return selected; }

    void SetItemEnabled(int index, bool enabled);
    virtual void OnMouseDown(const IDSImage::Point* point, ushort buttons);
    virtual uint GetViewDataSize();
    virtual void OnMouseLeave(const IDSImage::Point* point);
    virtual void Render();
    void SetSelected(uchar index);
    virtual void LoadViewData(const void* data);
    virtual void OnMouseUp(const IDSImage::Point* point, ushort buttons);
    CRadio();
    virtual ClassRegEntry* GetObjectClassTable();
    virtual ~CRadio();
    explicit CRadio(CDSImage::Point location);
    virtual void SaveViewData(void* data);

    void AddOption(CDsString label, uint flags);

    uchar HitTestRowAtPoint(const IDSImage::Point* point);
    void UpdateHover(const IDSImage::Point* point);
    virtual void OnMouseMove(const IDSImage::Point* point);
    virtual void OnMouseEnter(const IDSImage::Point* point);
};

C_ASSERT(sizeof(CRadio) == 0xa8);
