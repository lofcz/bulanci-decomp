#ifndef BULANCI_CDSIMAGEMOUSE_H
#define BULANCI_CDSIMAGEMOUSE_H

#include "CDSMouse.h"
#include "CDSImage.h"

class CDSImageMouse : public CDSMouse {
    CDSImage::RasterRef cursorImage;
    IDSImage::Point hotspot;
    CDSImage savedBackground;
    CDSRect cursorBounds;

public:
    enum { ClassId = 0x35 };

    CDSImageMouse() : cursorBounds(0, 0, 0, 0) {}
    // !DECL 0x0042ac80 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x0042ac80 END
    // !DECL 0x0042aca0 BEGIN
    // !DECL 0x0042aca0 END
    // !DECL 0x0042acb0 BEGIN
    // !DECL 0x0042acb0 END
    // !DECL 0x0042af00 BEGIN
    static void* __cdecl CreateObject();
    // !DECL 0x0042af00 END

    // !DECL 0x0042af60 BEGIN
    // !DECL 0x0042af60 END
    // !DECL 0x0042b9a0 BEGIN
    virtual void Draw();
    // !DECL 0x0042b9a0 END
    // !DECL 0x0042ba90 BEGIN
    virtual void Erase();
    // !DECL 0x0042ba90 END
};

STATIC_ASSERT(sizeof(CDSImageMouse) == 0x88);
#endif
