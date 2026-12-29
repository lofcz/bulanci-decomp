#include "CDSRect.h"

// !PROLOGUE BEGIN
static inline long Minimum(long a, long b) {
    return a > b ? b : a;
}

static inline long Maximum(long a, long b) {
    return a > b ? a : b;
}

static inline int ClampExtent(int value, int minimum, int maximum) {
    return Maximum(minimum, Minimum(value, maximum));
}
// !PROLOGUE END

// !FUNC 0x004032a0 BEGIN
// !FUNC 0x004032a0 END

// !FUNC 0x00404700 BEGIN
// !FUNC 0x00404700 END

// !FUNC 0x00433200 BEGIN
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
// !FUNC 0x00433200 END

// !FUNC 0x00433280 BEGIN
CDSRect& CDSRect::Intersect(const RECT& other) {
    left = Maximum(left, other.left);
    top = Maximum(top, other.top);
    right = Minimum(right, other.right);
    bottom = Minimum(bottom, other.bottom);
    return *this;
}
// !FUNC 0x00433280 END

// !FUNC 0x004332d0 BEGIN
CDSRect& CDSRect::ClampSize(const Size& minimum, const Size& maximum) {
    right = left + ClampExtent(right - left, minimum.width, maximum.width);
    bottom = top + ClampExtent(bottom - top, minimum.height, maximum.height);
    return *this;
}
// !FUNC 0x004332d0 END
