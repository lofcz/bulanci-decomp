#ifndef _C_WINDOW
#define _C_WINDOW

#include "CDSView.h"
#include "ViewRect.h"

// !DECL 0x00404e80 BEGIN
void DrawFrame(IDSImage* buffer, const RECT& bounds, int alpha, uint fill);
// !DECL 0x00404e80 END

class CWindow : public CDSView {
protected:
	bool fillBackground;
	struct ResourceRef {
        CDSObject::VirtualBase* value;
        ResourceRef() : value(0) {}
        ~ResourceRef() { if (value) value->ReleaseObject(); }
    };
    ResourceRef resource;
public:
	CWindow() {}
	// !DECL 0x00401910 BEGIN

	// !DECL 0x00401910 END
	CWindow(int left, int top, int right, int bottom, bool paintBackground) {
        bounds.left = left;
        bounds.top = top;
        bounds.right = right;
        bounds.bottom = bottom;
        fillBackground = paintBackground;
        EnableEvents(0x77f);
        EnableOptions(1);
    }

	// !DECL 0x00403d60 BEGIN
	/* 403D60 */ virtual bool CDSView_OnKeyDown(uchar key, bool repeat);
	// !DECL 0x00403d60 END
	// !DECL 0x004049b0 BEGIN
	/* 4049B0 */ virtual char** GetObjectClassTable();
	// !DECL 0x004049b0 END
	// !DECL 0x00405560 BEGIN
	/* 405560 */ CWindow(ViewRect rect, bool paintBackground);
	// !DECL 0x00405560 END
	// !DECL 0x004055c0 BEGIN
	/* 4055C0 */ virtual void Render();
	// !DECL 0x004055c0 END
	// !DECL 0x004064e0 BEGIN
	/* 4064E0 */ static CWindow* Create();
	// !DECL 0x004064e0 END
	// !DECL 0x0040bc10 BEGIN
	// !DECL 0x0040bc10 END
	// !DECL 0x0040be20 BEGIN
	// !DECL 0x0040be20 END
	// !DECL 0x0040c540 BEGIN
	// !DECL 0x0040c540 END
	// !DECL 0x0040f120 BEGIN
	// !DECL 0x0040f120 END
	// !DECL 0x0042ccd0 BEGIN
	/* 42CCD0 */ bool FocusSibling(bool forward);
	// !DECL 0x0042ccd0 END
};

STATIC_ASSERT(sizeof(CWindow) == 0x70);

#endif
