#ifndef BULANCI_CICON_H
#define BULANCI_CICON_H

#include "CDSView.h"
#include "CDSImage.h"

class CIcon : public CDSView {
    enum State { Normal, Hover, Pressed, StateCount };
    enum { DisabledOpacity = 128, FullOpacity = 255 };

    CDSImage::RasterRef states[StateCount];
    bool pressed;
    ushort command;

public:
    enum { ClassId = 0x809 };

    // !DECL 0x00406570 BEGIN
    static void* __cdecl CreateObject();
    // !DECL 0x00406570 END
    // !DECL 0x00403070 BEGIN
    virtual void OnMouseDown(const int*, ushort buttons);
    // !DECL 0x00403070 END
    // !DECL 0x004030a0 BEGIN
    virtual void OnMouseEnter(const int*);
    virtual void OnMouseLeave(const int*);
    // !DECL 0x004030a0 END
    // !DECL 0x00403e40 BEGIN
    virtual void Render();
    // !DECL 0x00403e40 END
    // !DECL 0x00403ea0 BEGIN
    virtual void OnMouseUp(const int* point, ushort buttons);
    // !DECL 0x00403ea0 END
    // !DECL 0x004049e0 BEGIN
    CIcon();
    // !DECL 0x004049e0 END
    // !DECL 0x00404a60 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x00404a60 END
    // !DECL 0x00404a70 BEGIN
    // !DECL 0x00404a70 END
    // !DECL 0x00404a80 BEGIN
    // !DECL 0x00404a80 END
    // !DECL 0x00404a90 BEGIN
    // !DECL 0x00404a90 END
    // !DECL 0x00404aa0 BEGIN
    // !DECL 0x00404aa0 END
    // !DECL 0x004065e0 BEGIN
    // !DECL 0x004065e0 END
    // !DECL 0x004086e0 BEGIN
    CIcon(IDSImage::Point origin, ushort message, const uint* imageIds);
    // !DECL 0x004086e0 END
};
STATIC_ASSERT(sizeof(CIcon) == 0x78);

#endif
