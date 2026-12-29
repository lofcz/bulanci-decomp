#pragma once

#include "CDSMouse.h"
#include "CDSImage.h"

class CDSImageMouse : public CDSMouse {
    CDSImage::RasterRef cursorImage;
    IDSImage::Point hotspot;
    CDSImage savedBackground;
    CDSRect cursorBounds;
public:
    enum { ClassId = 0x35 };
    static ClassRegEntry classInfo;

    CDSImageMouse() : cursorBounds(0, 0, 0, 0) {}
    virtual ClassRegEntry* GetObjectClassTable();
    static void* __cdecl CreateObject();

    virtual void Draw();
    virtual void Erase();
};

STATIC_ASSERT(sizeof(CDSImageMouse) == 0x88);
