#pragma once

#include <globals.h>

STATIC_ASSERT(sizeof(BITMAPFILEHEADER) == 14);
STATIC_ASSERT(sizeof(BITMAPINFOHEADER) == 40);
STATIC_ASSERT(sizeof(RGBQUAD) == 4);
STATIC_ASSERT(sizeof(BITMAPINFO) == 44);
