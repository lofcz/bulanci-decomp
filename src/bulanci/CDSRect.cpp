#include "CDSRect.h"

static inline long Minimum(long a, long b) {
    return a > b ? b : a;
}

static inline long Maximum(long a, long b) {
    return a > b ? a : b;
}

static inline int ClampExtent(int value, int minimum, int maximum) {
    return Maximum(minimum, Minimum(value, maximum));
}

CDSRect& CDSRect::Union(const CDSRect& other) {
    if (other.IsEmpty())
        return *this;
    if (IsEmpty()) {
        *this = other;
    } else {
        left = Minimum(left, other.left);
        top = Minimum(top, other.top);
        right = Maximum(right, other.right);
        bottom = Maximum(bottom, other.bottom);
    }
    return *this;
}

CDSRect& CDSRect::Intersect(const RECT& other) {
    left = Maximum(left, other.left);
    top = Maximum(top, other.top);
    right = Minimum(right, other.right);
    bottom = Minimum(bottom, other.bottom);
    return *this;
}

CDSRect& CDSRect::ClampSize(const Size& minimum, const Size& maximum) {
    right = left + ClampExtent(right - left, minimum.width, maximum.width);
    bottom = top + ClampExtent(bottom - top, minimum.height, maximum.height);
    return *this;
}
