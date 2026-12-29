#include "CDSRect.h"

// !PROLOGUE BEGIN
static inline long LowerBound(long a, long b) {
    return a > b ? b : a;
}

static inline long UpperBound(long a, long b) {
    return a > b ? a : b;
}

static inline int ClampExtent(int value, int minimum, int maximum) {
    return UpperBound(minimum, LowerBound(value, maximum));
}
// !PROLOGUE END

// !FUNC 0x004032a0 BEGIN
/* 4032A0-4032B8 00018 */
// src: reasoned from 4368D0. The inline method is defined in CDSRect.h.
// !FUNC 0x004032a0 END

// !FUNC 0x00404700 BEGIN
/* 404700-40472C 0002C */
// src: reasoned from the rectangle initialization in 42B5A0.
CDSRect::CDSRect(const RECT& rect) : RECT() {
    RECT::operator=(rect);
}
// !FUNC 0x00404700 END

// !FUNC 0x00404730 BEGIN
/* 404730-40478F 0005F */
// src: reasoned from the spatial query in 418300.
bool CDSRect::Overlaps(const RECT& other) const {
    CDSRect overlap = *this;
    return !overlap.Intersect(other).IsEmpty();
}
// !FUNC 0x00404730 END

// !FUNC 0x00433200 BEGIN
/* 433200-43327A 0007A */
// src: reasoned from the combined body and weapon rectangle in 41AF70.
CDSRect& CDSRect::Union(const CDSRect& other) {
    if (other.IsEmpty())
        return *this;
    if (IsEmpty()) {
        *this = other;
    } else {
        left = LowerBound(left, other.left);
        top = LowerBound(top, other.top);
        right = UpperBound(right, other.right);
        bottom = UpperBound(bottom, other.bottom);
    }
    return *this;
}
// !FUNC 0x00433200 END

// !FUNC 0x00433280 BEGIN
/* 433280-4332C8 00048 */
// src: reasoned from the overlap check at 404756.
CDSRect& CDSRect::Intersect(const RECT& other) {
    left = UpperBound(left, other.left);
    top = UpperBound(top, other.top);
    right = LowerBound(right, other.right);
    bottom = LowerBound(bottom, other.bottom);
    return *this;
}
// !FUNC 0x00433280 END

// !FUNC 0x004332d0 BEGIN
/* 4332D0-433320 00050 */
// src: reasoned from the view size constraints passed by 42C580 and 42CAE0.
CDSRect& CDSRect::ClampSize(const Size& minimum, const Size& maximum) {
    right = left + ClampExtent(right - left, minimum.width, maximum.width);
    bottom = top + ClampExtent(bottom - top, minimum.height, maximum.height);
    return *this;
}
// !FUNC 0x004332d0 END
