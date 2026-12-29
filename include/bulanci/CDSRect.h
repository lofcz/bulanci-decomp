#ifndef BULANCI_CDS_RECT_H
#define BULANCI_CDS_RECT_H

#include <globals.h>
#include "CDSImage.h"

class CDSRect : public RECT {
public:
	CDSRect() : RECT() {}
	CDSRect(long x1, long y1, long x2, long y2) {
		left = x1;
		top = y1;
		right = x2;
		bottom = y2;
	}
	// !DECL 0x00404700 BEGIN
	/* 404700 */ CDSRect(const RECT& rect);
	// !DECL 0x00404700 END
	CDSRect& operator=(const CDSRect& rect) {
		left = rect.left;
		top = rect.top;
		right = rect.right;
		bottom = rect.bottom;
		return *this;
	}
	void SetOrigin(const IDSImage::Point& origin) {
		left = origin.x;
		top = origin.y;
	}
	void SetCorner(int x, int y) {
		right = x;
		bottom = y;
	}
	void SetSize(const IDSImage::Point& size) {
		SetCorner(left + size.x, top + size.y);
	}
	// !DECL 0x00404730 BEGIN
	/* 404730 */ bool Overlaps(const RECT& other) const;
	// !DECL 0x00404730 END
	// !DECL 0x00433200 BEGIN
	/* 433200 */ CDSRect& Union(const CDSRect& other);
	// !DECL 0x00433200 END
	// !DECL 0x00433280 BEGIN
	/* 433280 */ CDSRect& Intersect(const RECT& other);
	// !DECL 0x00433280 END

	// !DECL 0x004032a0 BEGIN
	/* 4032A0 */ bool IsEmpty() const { return left >= right || top >= bottom; }
	// !DECL 0x004032a0 END
};

STATIC_ASSERT(sizeof(CDSRect) == sizeof(RECT));

#endif
