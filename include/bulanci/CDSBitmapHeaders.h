#pragma once

#include <globals.h>

C_ASSERT(sizeof(BITMAPFILEHEADER) == 14);
C_ASSERT(sizeof(BITMAPINFOHEADER) == 40);
C_ASSERT(sizeof(RGBTRIPLE) == 3);
C_ASSERT(sizeof(RGBQUAD) == 4);
C_ASSERT(sizeof(BITMAPINFO) == 44);

inline uint BitmapPaletteBytes(int colorCount) {
    return colorCount * sizeof(RGBQUAD);
}
