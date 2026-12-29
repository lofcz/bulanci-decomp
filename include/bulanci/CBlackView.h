#ifndef _C_BLACK_VIEW
#define _C_BLACK_VIEW

#include "CDSView.h"

class CBlackView : public CDSView {
	uint color;
	CBlackView();
public:
	explicit CBlackView(const RECT& rectangle) : CDSView(rectangle), color(0xffffff) {}
	void SetColor(uint value) {
		color = value;
		Invalidate(0, false);
	}
	// !DECL 0x00403520 BEGIN
	/* 403520 */ virtual ClassRegEntry* GetObjectClassTable();
	// !DECL 0x00403520 END
	// !DECL 0x00404590 BEGIN
	/* 404590 */ virtual void Render();
	// !DECL 0x00404590 END
	// !DECL 0x00404e00 BEGIN
	/* 404E00 */ static void* __cdecl CreateObject();
	// !DECL 0x00404e00 END
};

#endif
