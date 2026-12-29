#ifndef BULANCI_VIEW_RECT_H
#define BULANCI_VIEW_RECT_H

#include "CDSImage.h"

struct ViewRect {
    CDSImage::Point topLeft, bottomRight;

    ViewRect() {}
    ViewRect(const RECT& rect) {
        topLeft.x = rect.left;
        topLeft.y = rect.top;
        bottomRight.x = rect.right;
        bottomRight.y = rect.bottom;
    }

    ViewRect(const ViewRect& rect) {
        topLeft = rect.topLeft;
        bottomRight = rect.bottomRight;
    }

    ViewRect(int left, int top, int right, int bottom)
        : topLeft(left, top), bottomRight(right, bottom) {}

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

STATIC_ASSERT(sizeof(ViewRect) == 16);

#endif
