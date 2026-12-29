#ifndef _C_D_S_IMAGE_MOUSE
#define _C_D_S_IMAGE_MOUSE

#include "CDSMouse.h"
#include "CDSImage.h"

class CDSImageMouse : public CDSMouse {
    CDSImage::RasterRef cursor;
    CDSImage::Point hotspot;
    CDSImage savedBackground;
    CDSRect area;

public:
    CDSImageMouse() : area(0, 0, 0, 0) {}
    virtual void ReleaseObject();
    virtual CDSObject* GetOwner();
	// !DECL 0x0042ac80 BEGIN
	/* 42AC80 */ virtual ClassRegEntry* GetObjectClassTable();
	// !DECL 0x0042ac80 END
	// !DECL 0x0042aca0 BEGIN
	// Compiler-generated IDSReferenced deleting destructor adjustor.
	// !DECL 0x0042aca0 END
	// !DECL 0x0042acb0 BEGIN
	// Compiler-generated implicit destructor.
	// !DECL 0x0042acb0 END
	// !DECL 0x0042af00 BEGIN
    static CDSImageMouse* CreateObject();
	// !DECL 0x0042af00 END

	// !DECL 0x0042af60 BEGIN
	// Compiler-generated scalar deleting destructor.
	// !DECL 0x0042af60 END
	// !DECL 0x0042b9a0 BEGIN
	/* 42B9A0 */ virtual void Draw();
	// !DECL 0x0042b9a0 END
	// !DECL 0x0042ba90 BEGIN
	/* 42BA90 */ virtual void Erase();
	// !DECL 0x0042ba90 END
};

STATIC_ASSERT(sizeof(CDSImageMouse) == 0x88);
#endif
