#ifndef BULANCI_RASTER_PIXEL_H
#define BULANCI_RASTER_PIXEL_H

#include <stddef.h>
#include <limits.h>

namespace Raster {

typedef unsigned char uchar;
typedef unsigned int uint;
typedef signed int int32;

typedef char CheckByteWidth[CHAR_BIT == 8 ? 1 : -1];
typedef char CheckUintWidth[sizeof(uint) == 4 && UINT_MAX == 4294967295u ? 1 : -1];
typedef char CheckIntWidth[sizeof(int32) == 4 && INT_MAX == 2147483647 ? 1 : -1];

struct Rect {
    int32 left, top, right, bottom;
};
typedef char CheckRectSize[sizeof(Rect) == 16 ? 1 : -1];

enum Format { Indexed1, Indexed2, Indexed4, Indexed8, RGB565, BGR24, BGRA32 };

// Packed indices start at the high bits of each byte.
template<Format F>
struct Pixel {
    typedef char CheckPackedFormat[(F >= Indexed1 && F <= Indexed4) ? 1 : -1];
    enum { Bits = 1 << F, PerByte = 8 / Bits, Mask = (1 << Bits) - 1 };

    static uint Read(const uchar* row, int x) {
        const int shift = 8 - Bits - (x % PerByte) * Bits;
        return (row[x / PerByte] >> shift) & Mask;
    }
};

// Color planes use little-endian pixels and may begin at any byte boundary.
template<int Width>
struct DirectPixel {
    enum { Bytes = Width, Bits = Bytes * 8 };

    static uint Read(const uchar* row, int x) {
        const uchar* pixel = row + static_cast<ptrdiff_t>(x) * Bytes;
        uint value = 0;
        for (int i = 0; i < Bytes; ++i)
            value |= uint(pixel[i]) << (8 * i);
        return value;
    }

    static void Write(uchar* row, int x, uint value) {
        uchar* pixel = row + static_cast<ptrdiff_t>(x) * Bytes;
        for (int i = 0; i < Bytes; ++i)
            pixel[i] = static_cast<uchar>(value >> (8 * i));
    }
};

template<> struct Pixel<Indexed8> : DirectPixel<1> {};
template<> struct Pixel<RGB565> : DirectPixel<2> {};
template<> struct Pixel<BGR24> : DirectPixel<3> {};
template<> struct Pixel<BGRA32> : DirectPixel<4> {};

template<Format F>
inline uint Decode(uint raw, const uint* palette) {
    if (F <= Indexed8)
        return palette[raw];
    if (F == RGB565)
        return ((raw & 0xf800) << 8) | ((raw & 0x7e0) << 5) | ((raw & 31) << 3);
    return raw;
}

template<Format F>
inline uint Encode(uint rgb) {
    if (F == RGB565)
        return ((rgb >> 8) & 0xf800) | ((rgb >> 5) & 0x7e0) | ((rgb >> 3) & 31);
    return rgb;
}

} // namespace Raster

#endif
