#ifndef _C_COLOR_SET
#define _C_COLOR_SET

#include "CDSView.h"
#include "CDSImage.h"

class CColorSet : public CDSView {
    uchar colorIndex;
    uchar team;
    CDSImage::RasterRef palette;
    CColorSet() {}
public:
    virtual uint GetViewDataSize();
    virtual void SaveViewData(void* data);

	// !DECL 0x0040aed0 BEGIN
	/* 40AED0 */ virtual void Render();
	// !DECL 0x0040aed0 END
	// !DECL 0x0040b780 BEGIN
	/* 40B780 */ virtual ClassRegEntry* GetObjectClassTable();
	// !DECL 0x0040b780 END
	// !DECL 0x0040b790 BEGIN
	// Generated from the virtual destructor.
	// !DECL 0x0040b790 END
	// !DECL 0x0040b7a0 BEGIN
	// Generated from the virtual destructor.
	// !DECL 0x0040b7a0 END
	// !DECL 0x0040b7b0 BEGIN
	// Generated from the virtual destructor.
	// !DECL 0x0040b7b0 END
	// !DECL 0x0040b7c0 BEGIN
	// Generated from the virtual destructor.
	// !DECL 0x0040b7c0 END
	// !DECL 0x0040cc60 BEGIN
	/* 40CC60 */ void SetColorIndex(uchar index);
	// !DECL 0x0040cc60 END
	// !DECL 0x0040ccc0 BEGIN
	/* 40CCC0 */ virtual void LoadViewData(const void* data);
	// !DECL 0x0040ccc0 END
	// !DECL 0x0040e9f0 BEGIN
	/* 40E9F0 */ static void* __cdecl Create();
	// !DECL 0x0040e9f0 END
	// !DECL 0x0040ea80 BEGIN
	// Generated from the virtual destructor.
	// !DECL 0x0040ea80 END
	// !DECL 0x0040f580 BEGIN
	/* 40F580 */ virtual void OnMouseDown(const int* point, ushort buttons);
	// !DECL 0x0040f580 END

	// !DECL 0x0040ffd0 BEGIN
	/* 40FFD0 */ CColorSet(int x, int y, uchar teamIndex);
	// !DECL 0x0040ffd0 END
};

#endif
