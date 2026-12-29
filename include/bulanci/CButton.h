#ifndef _C_BUTTON
#define _C_BUTTON

#include "CDSView.h"
#include "CDSImage.h"
#include "CStaticText.h"
#include "CDsString.h"

class CButton : public CDSView {
    enum ImageState { NormalImage, HoverImage, PressedImage, ImageCount };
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

    virtual void OnMouseEnter(const int* point);
    virtual void OnMouseLeave(const int* point);

    // !DECL 0x004030b0 BEGIN
    void PlayClickSound();
    // !DECL 0x004030b0 END
    // !DECL 0x004030e0 BEGIN
    virtual void OnMouseDown(const int* point, ushort buttons);
    // !DECL 0x004030e0 END
    // !DECL 0x00403f20 BEGIN
    virtual void OnMouseUp(const int* point, ushort buttons);
    // !DECL 0x00403f20 END
    // !DECL 0x00403f90 BEGIN
    virtual bool CDSView_OnKeyDown(uchar key, bool systemKey);
    // !DECL 0x00403f90 END
    // !DECL 0x00404060 BEGIN
    virtual void OnEvent(ushort message, uint first, uint second);
    // !DECL 0x00404060 END
    // !DECL 0x00404b10 BEGIN
    CButton();
    // !DECL 0x00404b10 END
    // !DECL 0x00404ba0 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x00404ba0 END
    // !DECL 0x00404bb0 BEGIN
    // !DECL 0x00404bb0 END
    // !DECL 0x00404bc0 BEGIN
    // !DECL 0x00404bc0 END
    // !DECL 0x00404bd0 BEGIN
    // !DECL 0x00404bd0 END
    // !DECL 0x00405600 BEGIN
    virtual ~CButton();
    // !DECL 0x00405600 END
    // !DECL 0x004056b0 BEGIN
    virtual void Render();
    // !DECL 0x004056b0 END
    // !DECL 0x00406600 BEGIN
    static void* __cdecl CreateObject();
    // !DECL 0x00406600 END
    // !DECL 0x00406670 BEGIN
    // !DECL 0x00406670 END
    // !DECL 0x004087f0 BEGIN
    CButton(CDSImage::Point location, CDsString caption, ushort command, bool isDefault,
            int clickSound, void* imageResources);
    // !DECL 0x004087f0 END
};

STATIC_ASSERT(sizeof(CButton) == 0x98);

#endif
