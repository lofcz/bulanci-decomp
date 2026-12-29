#pragma once

#include "CDSMouse.h"
#include "CDSImage.h"

class CDSImageMouse : public CDSMouse {
    CDSImage::RasterRef cursorImage;
    IDSImage::Point hotspot;
    CDSImage savedBackground;
    CDSRect cursorBounds;

public:
    DS_DECLARE_CLASS(0x35);

    CDSImageMouse() : cursorBounds(0, 0, 0, 0) {}
    virtual ClassRegEntry* GetObjectClassTable();

    virtual void Draw();
    virtual void Erase();
};

C_ASSERT(sizeof(CDSImageMouse) == 0x88);
