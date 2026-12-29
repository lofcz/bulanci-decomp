#ifndef BULANCI_CDS_RECT_H
#define BULANCI_CDS_RECT_H

#include <globals.h>

class CDSRect : public RECT {
public:
	struct Size { int width, height; };
	Size GetSize() const {
		Size size = {right - left, bottom - top};
		return size;
	}
	CDSRect() : RECT() {}
	CDSRect(long x1, long y1, long x2, long y2) {
		left = x1;
		top = y1;
		right = x2;
		bottom = y2;
	}
	// !DECL 0x00404700 BEGIN
	/* 404700 */ CDSRect(const RECT& rect) {
		// The engine clears both corners before copying the Win32 rectangle.
		left = 0;
		top = 0;
		right = 0;
		bottom = 0;
		RECT::operator=(rect);
	}
	// !DECL 0x00404700 END
	// Each endpoint occupies two adjacent LONGs in the Win32 rectangle.
	struct Corner {
		long x, y;
		void Set(long left, long top) { x = left; y = top; }
		void Set(const Corner& point) { x = point.x; y = point.y; }
		void Offset(int dx, int dy) { x += dx; y += dy; }
		bool operator==(const Corner& point) const { return x == point.x && y == point.y; }
	};
	Corner& TopLeft() { return *reinterpret_cast<Corner*>(&left); }
	const Corner& TopLeft() const { return *reinterpret_cast<const Corner*>(&left); }
	Corner& BottomRight() { return *reinterpret_cast<Corner*>(&right); }
	const Corner& BottomRight() const { return *reinterpret_cast<const Corner*>(&right); }
	CDSRect& operator=(const CDSRect& rect) {
		TopLeft().Set(rect.TopLeft());
		BottomRight().Set(rect.BottomRight());
		return *this;
	}
	bool Contains(const CDSRect& other) const {
		return other.left >= left && other.top >= top &&
		       other.right <= right && other.bottom <= bottom;
	}
	bool operator==(const CDSRect& other) const {
		return TopLeft() == other.TopLeft() && BottomRight() == other.BottomRight();
	}
	template<class Point>
	CDSRect(const RECT* rect, const Point& size) {
		if (rect) {
			left = rect->left;
			top = rect->top;
			right = rect->right;
			bottom = rect->bottom;
		} else {
			left = 0;
			top = 0;
			right = size.x;
			bottom = size.y;
		}
	}
	template<class Point>
	void MoveTo(const Point& position) {
		CDSRect next(position.x, position.y, right - left + position.x, bottom - top + position.y);
		BottomRight().Set(next.BottomRight());
		TopLeft().Set(next.TopLeft());
	}
	void SetOrigin(int x, int y) {
		left = x;
		top = y;
	}
	void SetOrigin(const int* origin) {
		left = origin[0];
		top = origin[1];
	}
	template<class Point>
	void SetOrigin(const Point& origin) {
		left = origin.x;
		top = origin.y;
	}
	void SetCorner(int x, int y) {
		right = x;
		bottom = y;
	}
	template<class Point>
	void SetSize(const Point& size) {
		SetCorner(left + size.x, top + size.y);
	}
	void Offset(int x, int y) {
		TopLeft().Offset(x, y);
		BottomRight().Offset(x, y);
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
	// !DECL 0x004332d0 BEGIN
	/* 4332D0 */ CDSRect& ClampSize(const Size& minimum, const Size& maximum);
	// !DECL 0x004332d0 END

	// !DECL 0x004032a0 BEGIN
	/* 4032A0 */ bool IsEmpty() const { return left >= right || top >= bottom; }
	// !DECL 0x004032a0 END
	// !DECL 0x00429880 BEGIN
	/* 429880 */ uint Area() const {
		return IsEmpty() ? 0 : (right - left) * (bottom - top);
	}
	// !DECL 0x00429880 END
};

STATIC_ASSERT(sizeof(CDSRect::Corner) == 2 * sizeof(long));
STATIC_ASSERT(sizeof(CDSRect) == sizeof(RECT));

#endif
