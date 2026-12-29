#ifndef BULANCI_VIEW_RECT_H
#define BULANCI_VIEW_RECT_H

#include "CDSImage.h"

struct ViewRect {
    CDSImage::Point topLeft, bottomRight;

    ViewRect() {}
    ViewRect(const RECT& rect) { *this = rect; }

    ViewRect& operator=(const RECT& rect) {
        topLeft.x = rect.left;
        topLeft.y = rect.top;
        bottomRight.x = rect.right;
        bottomRight.y = rect.bottom;
        return *this;
    }

    ViewRect(const ViewRect& rect) {
        topLeft = rect.topLeft;
        bottomRight = rect.bottomRight;
    }

    ViewRect(int left, int top, int right, int bottom)
        : topLeft(left, top), bottomRight(right, bottom) {}

    void MoveTo(int x, int y) {
        bottomRight.Set(bottomRight.x + (x - topLeft.x),
                        bottomRight.y + (y - topLeft.y));
        topLeft.Set(x, y);
    }

    void SetSize(int width, int height) {
        bottomRight.Set(topLeft.x + width, topLeft.y + height);
    }

    RECT* AsRect() {
        return reinterpret_cast<RECT*>(this);
    }
    const RECT* AsRect() const {
        return reinterpret_cast<const RECT*>(this);
    }

    void CopyTo(RECT& value) const {
        value.left = topLeft.x;
        value.top = topLeft.y;
        value.right = bottomRight.x;
        value.bottom = bottomRight.y;
    }

    operator RECT() const {
        RECT value;
        CopyTo(value);
        return value;
    }
};

STATIC_ASSERT(sizeof(ViewRect) == sizeof(RECT));

#endif
