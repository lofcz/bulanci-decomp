#ifndef BULANCI_VIEW_RECT_H
#define BULANCI_VIEW_RECT_H

#include "CDSImage.h"

struct ViewRect {
    CDSImage::Point topLeft, bottomRight;

    ViewRect() {}
    ViewRect(const ViewRect& rect) {
        topLeft = rect.topLeft;
        bottomRight = rect.bottomRight;
    }

    ViewRect(int left, int top, int right, int bottom)
        : topLeft(left, top), bottomRight(right, bottom) {}
};

STATIC_ASSERT(sizeof(ViewRect) == 16);

#endif
