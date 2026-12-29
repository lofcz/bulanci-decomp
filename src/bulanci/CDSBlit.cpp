#include "CDSBlit.h"

namespace {

inline uint Read565(const uchar* pixel) {
    uint packed = pixel[0] | (pixel[1] << 8);
    return ((packed & 0xf800) << 8) | ((packed & 0x07e0) << 5) | ((packed & 0x001f) << 3);
}

inline void Write565(uchar* pixel, uint color) {
    uint packed = ((color >> 8) & 0xf800) | ((color >> 5) & 0x07e0) | ((color >> 3) & 0x001f);
    pixel[0] = static_cast<uchar>(packed);
    pixel[1] = static_cast<uchar>(packed >> 8);
}

// Each color component has its own opacity. The table stores signed
// differences scaled by the remaining destination weight.
inline uchar BlendComponent(const short* table, int dest, int source, int opacity) {
    return static_cast<uchar>(source + table[(dest - source + 255) * 256 + 255 - opacity]);
}

template<int Bytes>
inline void Paint(uchar* pixel, uint color, int alpha) {
    if (alpha != 0xffffff) {
        const short* table = static_cast<const short*>(DAT_004b84f8);
        uint dest = Bytes == 2 ? Read565(pixel) :
            (pixel[0] | (pixel[1] << 8) | (pixel[2] << 16));
        uint result = 0;
        for (int shift = 0; shift < 24; shift += 8) {
            uint component = BlendComponent(table, (dest >> shift) & 255,
                                            (color >> shift) & 255, (alpha >> shift) & 255);
            result |= component << shift;
        }
        color = result;
    }
    if (Bytes == 2) {
        Write565(pixel, color);
    } else {
        pixel[0] = static_cast<uchar>(color);
        pixel[1] = static_cast<uchar>(color >> 8);
        pixel[2] = static_cast<uchar>(color >> 16);
        // Blended BGRA writes leave the destination high byte intact.
        if (Bytes == 4 && alpha == 0xffffff)
            pixel[3] = static_cast<uchar>(color >> 24);
    }
}

template<int Bytes>
inline void Fill(int left, int top, int right, int bottom, void* plane, int stride,
                 uint color, int alpha) {
    if (!alpha)
        return;
    for (int y = top; y < bottom; ++y) {
        uchar* row = static_cast<uchar*>(plane) + y * stride;
        for (int x = left; x < right; ++x)
            Paint<Bytes>(row + x * Bytes, color, alpha);
    }
}

template<int Bytes>
inline void Fill(const RECT* area, void* plane, int stride, uint color, int alpha) {
    // A fully transparent fill returns before reading either the bounds or the plane.
    if (alpha)
        Fill<Bytes>(area->left, area->top, area->right, area->bottom, plane, stride, color, alpha);
}

} // namespace

// !FUNC 0x00445740 BEGIN
/* 445740-445900 001C0 */
void CDSBlit::FillColumn16(int x, int y, int endY, void* plane, int stride, uint color, int alpha) {
    Fill<2>(x, y, x + 1, endY, plane, stride, color, alpha);
}
// !FUNC 0x00445740 END

// !FUNC 0x00445900 BEGIN
/* 445900-445A6E 0016E */
void CDSBlit::FillColumn24(int x, int y, int endY, void* plane, int stride, uint color, int alpha) {
    Fill<3>(x, y, x + 1, endY, plane, stride, color, alpha);
}
// !FUNC 0x00445900 END

// !FUNC 0x00445a70 BEGIN
/* 445A70-445BC5 00155 */
void CDSBlit::FillColumn32(int x, int y, int endY, void* plane, int stride, uint color, int alpha) {
    Fill<4>(x, y, x + 1, endY, plane, stride, color, alpha);
}
// !FUNC 0x00445a70 END

// !FUNC 0x00445bd0 BEGIN
/* 445BD0-445D9A 001CA */
void CDSBlit::FillSpan16(int x, int y, int endX, void* plane, int stride, uint color, int alpha) {
    Fill<2>(x, y, endX, y + 1, plane, stride, color, alpha);
}
// !FUNC 0x00445bd0 END

// !FUNC 0x00445da0 BEGIN
/* 445DA0-445F0A 0016A */
void CDSBlit::FillSpan24(int x, int y, int endX, void* plane, int stride, uint color, int alpha) {
    Fill<3>(x, y, endX, y + 1, plane, stride, color, alpha);
}
// !FUNC 0x00445da0 END

// !FUNC 0x00445f10 BEGIN
/* 445F10-446059 00149 */
void CDSBlit::FillSpan32(int x, int y, int endX, void* plane, int stride, uint color, int alpha) {
    Fill<4>(x, y, endX, y + 1, plane, stride, color, alpha);
}
// !FUNC 0x00445f10 END

// !FUNC 0x00446060 BEGIN
/* 446060-446250 001F0 */
void CDSBlit::FillRect16(const RECT* area, void* plane, int stride, uint color, int alpha) {
    Fill<2>(area, plane, stride, color, alpha);
}
// !FUNC 0x00446060 END

// !FUNC 0x00446250 BEGIN
/* 446250-4463DE 0018E */
void CDSBlit::FillRect24(const RECT* area, void* plane, int stride, uint color, int alpha) {
    Fill<3>(area, plane, stride, color, alpha);
}
// !FUNC 0x00446250 END

// !FUNC 0x004463e0 BEGIN
/* 4463E0-44654F 0016F */
void CDSBlit::FillRect32(const RECT* area, void* plane, int stride, uint color, int alpha) {
    Fill<4>(area, plane, stride, color, alpha);
}
// !FUNC 0x004463e0 END
