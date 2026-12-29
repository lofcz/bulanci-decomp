#pragma once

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

    static void* __cdecl CreateObject();
    virtual void OnMouseDown(const int*, ushort buttons);
    virtual void OnMouseEnter(const int*);
    virtual void OnMouseLeave(const int*);
    virtual void Render();
    virtual void OnMouseUp(const int* point, ushort buttons);
    CIcon();
    virtual ClassRegEntry* GetObjectClassTable();
    CIcon(IDSImage::Point origin, ushort message, const uint* imageIds);
};
STATIC_ASSERT(sizeof(CIcon) == 0x78);
