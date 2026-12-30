#pragma once

#include <globals.h>

class CDSRect : public RECT {
public:
    struct Size {
        int width, height;
    };

    int Width() const { return right - left; }
    int Height() const { return bottom - top; }
    Size GetSize() const {
        Size size = { right - left, bottom - top };
        return size;
    }

    CDSRect() { Set(*this, 0, 0, 0, 0); }
    CDSRect(long x1, long y1, long x2, long y2) { Set(*this, x1, y1, x2, y2); }
    CDSRect(const RECT& rect) {
        left = 0;
        top = 0;
        right = 0;
        bottom = 0;
        RECT::operator=(rect);
    }

    struct Corner {
        long x, y;
        void Set(long left, long top) {
            x = left;
            y = top;
        }
        void Set(const Corner& point) {
            x = point.x;
            y = point.y;
        }
        void Offset(int dx, int dy) {
            x += dx;
            y += dy;
        }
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
        return other.left >= left && other.top >= top && other.right <= right && other.bottom <= bottom;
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
    void MoveTo(int x, int y) {
        BottomRight().Set(right + (x - left), bottom + (y - top));
        TopLeft().Set(x, y);
    }
    template<class Point>
    void MoveTo(const Point& position) {
        CDSRect next(position.x, position.y, right - left + position.x, bottom - top + position.y);
        BottomRight().Set(next.BottomRight());
        TopLeft().Set(next.TopLeft());
    }
    static RECT& Set(RECT& area, int x1, int y1, int x2, int y2) {
        area.left = x1;
        area.top = y1;
        area.right = x2;
        area.bottom = y2;
        return area;
    }
    void SetOrigin(int x, int y) {
        left = x;
        top = y;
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
    void OffsetByOrigin(const RECT& frame) {
        left += frame.left;
        top += frame.top;
        right += frame.left;
        bottom += frame.top;
    }
    bool Overlaps(const RECT& other) const {
        CDSRect overlap = *this;
        return !overlap.Intersect(other).IsEmpty();
    }
    CDSRect& Union(const CDSRect& other);
    CDSRect& Intersect(const RECT& other);
    CDSRect& ClampSize(const Size& minimum, const Size& maximum);

    void SetEmpty() { right = left; }
    bool IsEmpty() const { return left >= right || top >= bottom; }
    uint Area() const { return IsEmpty() ? 0 : (right - left) * (bottom - top); }
};

C_ASSERT(sizeof(CDSRect::Corner) == 2 * sizeof(long));
C_ASSERT(sizeof(CDSRect) == sizeof(RECT));
