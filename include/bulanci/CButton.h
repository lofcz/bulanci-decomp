#pragma once

#include "CDSView.h"
#include "CDSImage.h"
#include "CStaticText.h"
#include "CDsString.h"

class CButton : public CDSView {
    enum ImageState { NormalImage, HoverImage, PressedImage, ImageCount };
    static uint defaultImageKeys[ImageCount];

    CDSImage::RasterRef images[ImageCount];
    CStaticText::FontReference font;
    CStaticText::TextStyle style;
    ushort command;
    bool defaultButton;
    bool pressed;
    CDsString label;
    int clickSound;
public:
    enum { ClassId = 0x7da, Silent = -1 };
    static ClassRegEntry classInfo;

    virtual void OnMouseEnter(const IDSImage::Point* point);
    virtual void OnMouseLeave(const IDSImage::Point* point);

    void PlayClickSound();
    virtual void OnMouseDown(const IDSImage::Point* point, ushort buttons);
    virtual void OnMouseUp(const IDSImage::Point* point, ushort buttons);
    virtual bool OnKeyDown(uchar key, bool systemKey);
    virtual void OnEvent(ushort message, uint first, uint second);
    CButton();
    virtual ClassRegEntry* GetObjectClassTable();
    virtual ~CButton();
    virtual void Render();
    static void* __cdecl CreateObject();
    CButton(CDSImage::Point location, CDsString caption, ushort command, bool isDefault,
            int clickSound, const uint* imageResources);
};

STATIC_ASSERT(sizeof(CButton) == 0x98);
