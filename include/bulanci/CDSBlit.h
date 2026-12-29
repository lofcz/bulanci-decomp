#pragma once

#include <globals.h>

class CDSBlit {
public:
    static void FillColumn16(int x, int y, int endY, void* plane, int stride, uint color, int alpha);
    static void FillColumn24(int x, int y, int endY, void* plane, int stride, uint color, int alpha);
    static void FillColumn32(int x, int y, int endY, void* plane, int stride, uint color, int alpha);
    static void FillSpan16(int x, int y, int endX, void* plane, int stride, uint color, int alpha);
    static void FillSpan24(int x, int y, int endX, void* plane, int stride, uint color, int alpha);
    static void FillSpan32(int x, int y, int endX, void* plane, int stride, uint color, int alpha);
    static void FillRect16(const RECT* area, void* plane, int stride, uint color, int alpha);
    static void FillRect24(const RECT* area, void* plane, int stride, uint color, int alpha);
    static void FillRect32(const RECT* area, void* plane, int stride, uint color, int alpha);
};
