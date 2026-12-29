#include "CDSImage.h"
#include "ODSImage.h"
#include "CDSAllocator.h"
#include "CDSBitmapHeaders.h"

// !PROLOGUE BEGIN
#include "IDSStream.h"
#include <string.h>
#include "CDSBlit.h"
#include "CDSRasterBlit.h"
#include "CDSBackBuffer.h"
#include "CDSRect.h"
#include <math.h>

// Color count and bits per pixel use the same format index as the raster
// dispatch tables. The last slot is the unknown format.
int DAT_004b0030[CDSRasterBlit::FormatCount] = {
    2, 4, 16, 256, 65536, 16777216, 16777216, -1
};
uint DAT_004b0050[CDSRasterBlit::FormatCount] = {
    1, 2, 4, 8, 16, 24, 32, 0
};

struct PixelOps {
    uint (__cdecl *read)(int x, int y, int stride, const void* plane);
    void (__cdecl *write)(int x, int y, uint color, int stride, void* plane);

#if defined(_MSC_VER) && defined(_M_IX86)
    // VC8 saves ESI for readers, EDI for writers and EBX for the packed
    // write mask. Readers return the pixel directly in EAX.
#define PIXEL_ROW(ptr)                                     \
    __asm { mov ptr, plane }                               \
    __asm { mov eax, y }                                   \
    __asm { imul eax, stride }                             \
    __asm { add ptr, eax }

    // Indexed pixels start at the high end of each byte. CL holds the
    // shift needed to bring the selected pixel down to bit zero.
#define PACKED_PIXEL(ptr)                                  \
    enum {                                                 \
        bitShift = Bits == 4 ? 2 : Bits == 2 ? 1 : 0,      \
        byteShift = 3 - bitShift,                          \
        lastIndex = 8 / Bits - 1,                          \
        pixelMask = (1 << Bits) - 1                        \
    };                                                     \
    PIXEL_ROW(ptr)                                         \
    __asm { mov eax, x }                                   \
    __asm { shr eax, byteShift }                           \
    __asm { add ptr, eax }                                 \
    __asm { mov eax, x }                                   \
    __asm { and eax, lastIndex }                           \
    __asm { mov ecx, lastIndex }                           \
    __asm { sub ecx, eax }                                 \
    if (Bits > 1) __asm { shl ecx, bitShift }

#define BYTE_PIXEL(ptr)                                    \
    PIXEL_ROW(ptr)                                         \
    if (Bytes == 4) {                                      \
        __asm { mov eax, x }                               \
        __asm { shl eax, 2 }                               \
        __asm { add ptr, eax }                             \
    } else {                                               \
        __asm { add ptr, x }                               \
        if (Bytes >= 2) __asm { add ptr, x }               \
        if (Bytes == 3) __asm { add ptr, x }               \
    }

    template<uint Bits>
    static uint ReadPacked(int x, int y, int stride, const void* plane) {
        PACKED_PIXEL(esi)
        __asm {
            mov al, [esi]
            shr eax, cl
            and eax, pixelMask
        }
    }

    template<uint Bits>
    static void WritePacked(int x, int y, uint color, int stride, void* plane) {
        PACKED_PIXEL(edi)
        __asm {
            mov eax, color
            and eax, pixelMask
            shl eax, cl
            mov ebx, pixelMask
            shl ebx, cl
            not ebx
            mov dl, [edi]
            and edx, ebx
            or edx, eax
            mov [edi], dl
        }
    }

    // A 24-bit pixel uses a word and a byte, even at the end of a row.
    template<uint Bytes>
    static uint ReadBytes(int x, int y, int stride, const void* plane) {
        BYTE_PIXEL(esi)
        if (Bytes == 4) {
            __asm mov eax, [esi]
        } else {
            __asm xor eax, eax
            if (Bytes == 3) {
                __asm mov al, [esi + 2]
                __asm shl eax, 16
            }
            if (Bytes == 1) {
                __asm mov al, [esi]
            } else {
                __asm mov ax, [esi]
            }
        }
    }

    template<uint Bytes>
    static void WriteBytes(int x, int y, uint color, int stride, void* plane) {
        BYTE_PIXEL(edi)
        __asm mov eax, color
        if (Bytes == 4) {
            __asm mov [edi], eax
        } else if (Bytes == 1) {
            __asm mov [edi], al
        } else {
            __asm mov [edi], ax
            if (Bytes == 3) {
                __asm shr eax, 16
                __asm mov [edi + 2], al
            }
        }
    }

#undef BYTE_PIXEL
#undef PACKED_PIXEL
#undef PIXEL_ROW
#else
    // Indexed pixels start at the high end of each byte.
    template<uint Bits>
    static uint ReadPacked(int x, int y, int stride, const void* plane) {
        const uint perByte = 8 / Bits;
        const uint shift = (perByte - 1 - x % perByte) * Bits;
        const uchar* row = static_cast<const uchar*>(plane) + y * stride;
        return (row[x / perByte] >> shift) & ((1u << Bits) - 1);
    }

    template<uint Bits>
    static void WritePacked(int x, int y, uint color, int stride, void* plane) {
        const uint perByte = 8 / Bits;
        const uint shift = (perByte - 1 - x % perByte) * Bits;
        const uint mask = (1u << Bits) - 1;
        uchar* row = static_cast<uchar*>(plane) + y * stride;
        uchar& pixel = row[x / perByte];
        pixel = static_cast<uchar>((pixel & ~(mask << shift)) | ((color & mask) << shift));
    }

    // Byte addressing also handles the unaligned rows of packed images.
    template<uint Bytes>
    static uint ReadBytes(int x, int y, int stride, const void* plane) {
        const uchar* pixel = static_cast<const uchar*>(plane) + y * stride + x * Bytes;
        uint value = 0;
        for (uint i = 0; i < Bytes; ++i)
            value |= static_cast<uint>(pixel[i]) << (8 * i);
        return value;
    }

    template<uint Bytes>
    static void WriteBytes(int x, int y, uint color, int stride, void* plane) {
        uchar* pixel = static_cast<uchar*>(plane) + y * stride + x * Bytes;
        for (uint i = 0; i < Bytes; ++i)
            pixel[i] = static_cast<uchar>(color >> (8 * i));
    }
#endif
};

PixelOps pixelOps_004b0070[CDSRasterBlit::FormatCount] = {
    {PixelOps::ReadPacked<1>, PixelOps::WritePacked<1>},
    {PixelOps::ReadPacked<2>, PixelOps::WritePacked<2>},
    {PixelOps::ReadPacked<4>, PixelOps::WritePacked<4>},
    {PixelOps::ReadBytes<1>, PixelOps::WriteBytes<1>},
    {PixelOps::ReadBytes<2>, PixelOps::WriteBytes<2>},
    {PixelOps::ReadBytes<3>, PixelOps::WriteBytes<3>},
    {PixelOps::ReadBytes<4>, PixelOps::WriteBytes<4>},
    {0, 0}
};

static inline CDSRect BlitBounds(const RECT* area, const IDSImage::Point& size) {
    if (!area)
        return CDSRect(0, 0, size.x, size.y);
    return CDSRect(area->left, area->top, area->right, area->bottom);
}

static inline int RectWidth(const RECT& area) { return area.right - area.left; }
static inline int RectHeight(const RECT& area) { return area.bottom - area.top; }

static inline void TranslateRect(CDSRect& area, int x, int y) {
    area.left += x;
    area.top += y;
    area.right += x;
    area.bottom += y;
}

namespace {
// The snapshot owns the slots. Each callback can change the live subscriber list.
struct TrackSwitchNotification {
    IDSImage* from;
    IDSImage* to;
    void* const* entries;
    int remaining;

    void NotifyNext() {
        static_cast<ODSImage*>(entries[--remaining])->OnTrackSwitch(from, to);
    }
};

static inline TrackSwitchNotification BeginTrackSwitch(
        const CDynPtrArray& snapshot, IDSImage* from, IDSImage* to) {
    TrackSwitchNotification event = {from, to, snapshot.entries, snapshot.size};
    return event;
}
}
// !PROLOGUE END

// !FUNC 0x00435d00 BEGIN
/* 435D00-435D30 00030 */
template uint PixelOps::ReadPacked<1>(int, int, int, const void*);
// !FUNC 0x00435d00 END

// !FUNC 0x00435d30 BEGIN
/* 435D30-435D62 00032 */
template uint PixelOps::ReadPacked<2>(int, int, int, const void*);
// !FUNC 0x00435d30 END

// !FUNC 0x00435d70 BEGIN
/* 435D70-435DA2 00032 */
template uint PixelOps::ReadPacked<4>(int, int, int, const void*);
// !FUNC 0x00435d70 END

// !FUNC 0x00435db0 BEGIN
/* 435DB0-435DCA 0001A */
template uint PixelOps::ReadBytes<1>(int, int, int, const void*);
// !FUNC 0x00435db0 END

// !FUNC 0x00435dd0 BEGIN
/* 435DD0-435DEF 0001F */
template uint PixelOps::ReadBytes<2>(int, int, int, const void*);
// !FUNC 0x00435dd0 END

// !FUNC 0x00435df0 BEGIN
/* 435DF0-435E19 00029 */
template uint PixelOps::ReadBytes<3>(int, int, int, const void*);
// !FUNC 0x00435df0 END

// !FUNC 0x00435e20 BEGIN
/* 435E20-435E3D 0001D */
template uint PixelOps::ReadBytes<4>(int, int, int, const void*);
// !FUNC 0x00435e20 END

// !FUNC 0x00435e40 BEGIN
/* 435E40-435E85 00045 */
template void PixelOps::WritePacked<1>(int, int, uint, int, void*);
// !FUNC 0x00435e40 END

// !FUNC 0x00435e90 BEGIN
/* 435E90-435ED7 00047 */
template void PixelOps::WritePacked<2>(int, int, uint, int, void*);
// !FUNC 0x00435e90 END

// !FUNC 0x00435ee0 BEGIN
/* 435EE0-435F27 00047 */
template void PixelOps::WritePacked<4>(int, int, uint, int, void*);
// !FUNC 0x00435ee0 END

// !FUNC 0x00435f30 BEGIN
/* 435F30-435F4C 0001C */
template void PixelOps::WriteBytes<1>(int, int, uint, int, void*);
// !FUNC 0x00435f30 END

// !FUNC 0x00435f50 BEGIN
/* 435F50-435F71 00021 */
template void PixelOps::WriteBytes<2>(int, int, uint, int, void*);
// !FUNC 0x00435f50 END

// !FUNC 0x00435f80 BEGIN
/* 435F80-435FAB 0002B */
template void PixelOps::WriteBytes<3>(int, int, uint, int, void*);
// !FUNC 0x00435f80 END

// !FUNC 0x00435fb0 BEGIN
/* 435FB0-435FD1 00021 */
template void PixelOps::WriteBytes<4>(int, int, uint, int, void*);
// !FUNC 0x00435fb0 END

// !FUNC 0x0047d480 BEGIN
/* 47D480-47D498 00018 */
CDSClassRegistry DAT_004b8268(IDSImage::InterfaceId);
// !FUNC 0x0047d480 END

// !FUNC 0x0047eb00 BEGIN
/* 47EB00-47EB01 00001 */
// Compiler-generated exit callback for DAT_004b8268.
// !FUNC 0x0047eb00 END

// !FUNC 0x0047d4a0 BEGIN
/* 47D4A0-47D4C2 00022 */
ClassRegEntry imageClass(0x1c, &DAT_004b7bfc, CDSImage::CreateObject);
// !FUNC 0x0047d4a0 END

// !FUNC 0x0047eb10 BEGIN
/* 47EB10-47EB11 00001 */
// Compiler-generated exit callback for imageClass.
// !FUNC 0x0047eb10 END

// !FUNC 0x0047d4d0 BEGIN
/* 47D4D0-47D4F5 00025 */
CDSInterfaceLink imageInterface(&imageClass, &DAT_004b8268,
    CastClassInterface<CDSImage, IDSImage>);
// !FUNC 0x0047d4d0 END

// !FUNC 0x0047eb20 BEGIN
/* 47EB20-47EB21 00001 */
// Compiler-generated exit callback for imageInterface.
// !FUNC 0x0047eb20 END

// !FUNC 0x0047d500 BEGIN
/* 47D500-47D525 00025 */
CDSInterfaceLink imageReferenced(&imageClass, &DAT_004b7c20,
    CastClassInterface<CDSImage, IDSReferenced>);
// !FUNC 0x0047d500 END

// !FUNC 0x0047eb30 BEGIN
/* 47EB30-47EB31 00001 */
// Compiler-generated exit callback for imageReferenced.
// !FUNC 0x0047eb30 END

// !FUNC 0x0047d530 BEGIN
/* 47D530-47D555 00025 */
CDSInterfaceLink imageStreamable(&imageClass, &DAT_004b7cd8,
    CastClassInterface<CDSImage, IDSStreamable>);
// !FUNC 0x0047d530 END

// !FUNC 0x0047eb40 BEGIN
/* 47EB40-47EB41 00001 */
// Compiler-generated exit callback for imageStreamable.
// !FUNC 0x0047eb40 END

// !FUNC 0x0047d560 BEGIN
/* 47D560-47D585 00025 */
CDSInterfaceLink imageResource(&imageClass, &DAT_004b7f04,
    CastClassInterface<CDSImage, IDSResource>);
// !FUNC 0x0047d560 END

// !FUNC 0x0047eb50 BEGIN
/* 47EB50-47EB51 00001 */
// Compiler-generated exit callback for imageResource.
// !FUNC 0x0047eb50 END

// !FUNC 0x00437290 BEGIN
/* 437290-4372A8 00018 */
void* CDSImage::CreateObject() {
    return new CDSImage;
}
// !FUNC 0x00437290 END

void CDSImage::RasterRef::Clear() {
    if (image)
        image->Release();
    image = 0;
}

// !FUNC 0x00425620 BEGIN
/* 425620-4256B5 00095 */
CDSImage::CDSImage(const Point& size, int type, char packed) : IDSImage(size, type, packed) {}
// !FUNC 0x00425620 END

// !FUNC 0x004256c0 BEGIN
/* 4256C0-42572E 0006E */
// Generated by VC8 for the implicit virtual destructor.
// !FUNC 0x004256c0 END

CDSObject* CDSImage::GetOwner() {
    return this;
}

// !FUNC 0x004255e0 BEGIN
/* 4255E0-4255E6 00006 */
CDSClassRegistry* IDSImage::GetInterfaceTypeInfo() {
    return &DAT_004b8268;
}
// !FUNC 0x004255e0 END

// !FUNC 0x004255f0 BEGIN
/* 4255F0-4255F6 00006 */
ClassRegEntry* CDSImage::GetObjectClassTable() {
    return &imageClass;
}
// !FUNC 0x004255f0 END

// !FUNC 0x00425600 BEGIN
/* 425600-425608 00008 */
// Generated by VC8 for the IDSStreamable owner adjustment.
// !FUNC 0x00425600 END

// !FUNC 0x00425610 BEGIN
/* 425610-425618 00008 */
// Generated by VC8 for the IDSImage destructor adjustment.
// !FUNC 0x00425610 END

// !FUNC 0x00431d90 BEGIN
/* 431D90-431D98 00008 */
// Generated by VC8 for the IDSReferenced owner adjustment.
// !FUNC 0x00431d90 END

// !FUNC 0x00431dc0 BEGIN
/* 431DC0-431DC8 00008 */
// Generated by VC8 for the IDSImage release adjustment.
// !FUNC 0x00431dc0 END

// !FUNC 0x00431dd0 BEGIN
/* 431DD0-431DD8 00008 */
// Generated by VC8 for the IDSStreamable release adjustment.
// !FUNC 0x00431dd0 END

// !FUNC 0x004322d0 BEGIN
/* 4322D0-4322D8 00008 */
// Generated by VC8 for the IDSResource owner adjustment.
// !FUNC 0x004322d0 END

// !FUNC 0x004322f0 BEGIN
/* 4322F0-432319 00029 */
void CDSImage::ReleaseObject() {
    ReleaseRef();
}
// !FUNC 0x004322f0 END

// !FUNC 0x00432320 BEGIN
/* 432320-432328 00008 */
// Generated by VC8 for the IDSResource release adjustment.
// !FUNC 0x00432320 END

// !FUNC 0x00437520 BEGIN
/* 437520-437528 00008 */
// Generated by VC8 for the IDSStreamable destructor adjustment.
// !FUNC 0x00437520 END

// !FUNC 0x00437530 BEGIN
/* 437530-437538 00008 */
// Generated by VC8 for the IDSResource destructor adjustment.
// !FUNC 0x00437530 END

// !FUNC 0x00437540 BEGIN
/* 437540-437548 00008 */
// Generated by VC8 for the IDSReferenced destructor adjustment.
// !FUNC 0x00437540 END

// !FUNC 0x00437550 BEGIN
/* 437550-437558 00008 */
// Generated by VC8 for the IDSReferenced release adjustment.
// !FUNC 0x00437550 END

// !FUNC 0x004375c0 BEGIN
/* 4375C0-4375DE 0001E */
// Generated by VC8 for the scalar deleting destructor.
// !FUNC 0x004375c0 END

// !FUNC 0x00435c20 BEGIN
/* 435C20-435C64 00044 */
int CDSColor::ColorDistanceL1(CDSColor color) const {
    return abs(color.red - red) + abs(color.green - green) + abs(color.blue - blue);
}
// !FUNC 0x00435c20 END

// !FUNC 0x00435c70 BEGIN
/* 435C70-435CF8 00088 */
// The switch includes its jump table at 435CB8 and case index table at 435CD8.
int IDSImage::MapBitCountToFormat(int bitCount) {
    switch (bitCount) {
    case 1:  return 0;
    case 2:  return 1;
    case 4:  return 2;
    case 8:  return 3;
    case 16: return 4;
    case 24: return 5;
    case 32: return 6;
    default: return 7;
    }
}
// !FUNC 0x00435c70 END

// !FUNC 0x00435fe0 BEGIN
/* 435FE0-43601F 0003F */
int IDSImage::ComputeBufferSize(char omitPalette) {
    if (paletteEntries && format <= 3)
        return stride * dimensions.y + (omitPalette ? 0 : paletteEntries * 4);
    return stride * dimensions.y;
}
// !FUNC 0x00435fe0 END

// !FUNC 0x00425460 BEGIN
/* 425460-4254EE 0008E */
IDSImage::IDSImage(const Point& size, int type, char packed) {
    CDSImage_Allocate(size.x, size.y, type, packed, -1);
}
// !FUNC 0x00425460 END

// !FUNC 0x004254f0 BEGIN
/* 4254F0-42557D 0008D */
IDSImage::~IDSImage() {
    FreeBuffers();
}
// !FUNC 0x004254f0 END

// !FUNC 0x00436020 BEGIN
/* 436020-436055 00035 */
bool IDSImage::CDSBmpImage_ValidateStride(char packed) {
    if (packed)
        return (DAT_004b0050[format] * dimensions.x + 7) / 8 == stride;
    return (stride & 3) == 0;
}
// !FUNC 0x00436020 END

// !FUNC 0x00436060 BEGIN
/* 436060-4360CA 0006A */
void IDSImage::CDSBmpImage_FillBitmapInfoHeader(BITMAPINFOHEADER* out) {
    int colors = 0;
    if (paletteEntries > 0 && paletteEntries <= 256)
        colors = paletteEntries;
    out->biSize = sizeof(*out);
    out->biBitCount = static_cast<WORD>(DAT_004b0050[format]);
    out->biClrImportant = 0;
    out->biClrUsed = paletteEntries == colors ? 0 : colors;
    out->biCompression = 0;
    out->biHeight = dimensions.y;
    out->biWidth = dimensions.x;
    out->biPlanes = 1;
    out->biSizeImage = stride * dimensions.y;
    out->biXPelsPerMeter = 0;
    out->biYPelsPerMeter = 0;
}
// !FUNC 0x00436060 END

// !FUNC 0x004360d0 BEGIN
/* 4360D0-4360E9 00019 */
void* IDSImage::GetPaletteBuffer() {
    if (pixels.get() && paletteEntries > 0 && paletteEntries <= 256)
        return pixels.get();
    return 0;
}
// !FUNC 0x004360d0 END

// !FUNC 0x004360f0 BEGIN
/* 4360F0-43610B 0001B */
void* IDSImage::GetColorPlane() {
    if (!pixels.get())
        return 0;
    if (paletteEntries > 0 && paletteEntries <= 256)
        return pixels.get() + paletteEntries * 4;
    return pixels.get();
}
// !FUNC 0x004360f0 END

// !FUNC 0x00436110 BEGIN
/* 436110-436125 00015 */
CDSColor IDSImage::GetPaletteEntry(int index) {
    return static_cast<CDSColor*>(GetPaletteBuffer())[index];
}
// !FUNC 0x00436110 END

// !FUNC 0x00436130 BEGIN
/* 436130-43615A 0002A */
uint IDSImage::ReadPixel(int x, int y) {
    return pixelOps_004b0070[format].read(x, y, stride, GetColorPlane());
}
// !FUNC 0x00436130 END

// !FUNC 0x00436160 BEGIN
/* 436160-436191 00031 */
bool IDSImage::WritePixel(int x, int y, uint pixel) {
    pixelOps_004b0070[format].write(x, y, pixel, stride, GetColorPlane());
    return true;
}
// !FUNC 0x00436160 END

// !FUNC 0x004361a0 BEGIN
/* 4361A0-436202 00062 */
CDSColor IDSImage::ReadColor(int x, int y) {
    uint pixel = pixelOps_004b0070[format].read(x, y, stride, GetColorPlane());
    return HasPalette() ? GetPaletteEntry(pixel) : CDSColor(pixel);
}
// !FUNC 0x004361a0 END

// !FUNC 0x00436210 BEGIN
/* 436210-436267 00057 */
int IDSImage::FindNearestPaletteIndex(CDSColor color) {
    int count = paletteEntries;
    int bestDistance = 1000;
    int bestIndex = -1;
    CDSColor* palette = static_cast<CDSColor*>(GetPaletteBuffer());
    while (count) {
        --count;
        int distance = color.ColorDistanceL1(palette[count]);
        if (distance < bestDistance) {
            if (!distance)
                return count;
            bestIndex = count;
            bestDistance = distance;
        }
    }
    return bestIndex;
}
// !FUNC 0x00436210 END

// !FUNC 0x00436270 BEGIN
/* 436270-4362F0 00080 */
bool IDSImage::WriteColor(int x, int y, CDSColor color) {
    if (HasPalette()) {
        int index = FindNearestPaletteIndex(color);
        pixelOps_004b0070[format].write(x, y, index, stride, GetColorPlane());
    } else {
        pixelOps_004b0070[format].write(x, y, color.value, stride, GetColorPlane());
    }
    return true;
}
// !FUNC 0x00436270 END

// !FUNC 0x004362f0 BEGIN
/* 4362F0-43630E 0001E */
uint IDSImage::ComputeAllocationSize() {
    return (ComputeBufferSize(0) + 11u) / 12 * 12;
}
// !FUNC 0x004362f0 END

// !FUNC 0x00436310 BEGIN
/* 436310-436418 00108 */
void IDSImage::DrawHorizontalLine(int x, int y, int endX, uint color, int alpha) {
    if (y < clip.top || y >= clip.bottom)
        return;
    if (x > endX) {
        int temp = x;
        x = endX;
        endX = temp;
    }
    x = x > clip.left ? x : clip.left;
    endX = endX > clip.right ? clip.right : endX;
    if (x >= endX)
        return;

    switch (format) {
    case 4:
        CDSBlit::FillSpan16(x, y, endX, GetColorPlane(), stride, color, alpha);
        break;
    case 5:
        CDSBlit::FillSpan24(x, y, endX, GetColorPlane(), stride, color, alpha);
        break;
    case 6:
        CDSBlit::FillSpan32(x, y, endX, GetColorPlane(), stride, color, alpha);
        break;
    default:
        for (; x < endX; ++x)
            pixelOps_004b0070[format].write(x, y, color, stride, GetColorPlane());
    }
}
// !FUNC 0x00436310 END

// !FUNC 0x00436420 BEGIN
/* 436420-436528 00108 */
void IDSImage::DrawVerticalLine(int x, int y, int endY, uint color, int alpha) {
    if (x < clip.left || x >= clip.right)
        return;
    if (y > endY) {
        int temp = y;
        y = endY;
        endY = temp;
    }
    y = y > clip.top ? y : clip.top;
    endY = endY > clip.bottom ? clip.bottom : endY;
    if (y >= endY)
        return;

    switch (format) {
    case 4:
        CDSBlit::FillColumn16(x, y, endY, GetColorPlane(), stride, color, alpha);
        break;
    case 5:
        CDSBlit::FillColumn24(x, y, endY, GetColorPlane(), stride, color, alpha);
        break;
    case 6:
        CDSBlit::FillColumn32(x, y, endY, GetColorPlane(), stride, color, alpha);
        break;
    default:
        for (; y < endY; ++y)
            pixelOps_004b0070[format].write(x, y, color, stride, GetColorPlane());
    }
}
// !FUNC 0x00436420 END

// !FUNC 0x00436530 BEGIN
/* 436530-4365EA 000BA */
void IDSImage::DrawRectOutline(const RECT* area, uint color, int alpha) {
    RECT rect;
    if (area)
        rect = *area;
    else {
        rect.left = 0;
        rect.top = 0;
        rect.right = dimensions.x;
        rect.bottom = dimensions.y;
    }

    DrawHorizontalLine(rect.left, rect.top, rect.right, color, alpha);
    if (rect.top + 1 < rect.bottom) {
        DrawHorizontalLine(rect.left, rect.bottom - 1, rect.right, color, alpha);
        if (rect.top + 2 < rect.bottom) {
            DrawVerticalLine(rect.left, rect.top + 1, rect.bottom - 1, color, alpha);
            DrawVerticalLine(rect.right - 1, rect.top + 1, rect.bottom - 1, color, alpha);
        }
    }
}
// !FUNC 0x00436530 END

// !FUNC 0x004365f0 BEGIN
/* 4365F0-436748 00158 */
void IDSImage::FillRect(const RECT* area, uint color, int alpha) {
    CDSRect rect(area, dimensions);
    rect.Intersect(clip);
    if (rect.IsEmpty())
        return;
    switch (format) {
    case 4:
        CDSBlit::FillRect16(&rect, GetColorPlane(), stride, color, alpha);
        break;
    case 5:
        CDSBlit::FillRect24(&rect, GetColorPlane(), stride, color, alpha);
        break;
    case 6:
        CDSBlit::FillRect32(&rect, GetColorPlane(), stride, color, alpha);
        break;
    default:
        for (int y = rect.top; y < rect.bottom; ++y)
            for (int x = rect.left; x < rect.right; ++x)
                pixelOps_004b0070[format].write(x, y, color, stride, GetColorPlane());
    }
}
// !FUNC 0x004365f0 END

// !FUNC 0x00436750 BEGIN
/* 436750-436759 00009 */
void IDSImage::ClearBufferPointers() {
    pixels.data = 0;
    mask.data = 0;
}
// !FUNC 0x00436750 END

// !FUNC 0x00436760 BEGIN
/* 436760-436768 00008 */
void IDSImage::ClearMaskPointer() {
    mask.data = 0;
}
// !FUNC 0x00436760 END

// !FUNC 0x00436770 BEGIN
/* 436770-4368D0 00160 */
void IDSImage::BlitOpaqueFallback(const RECT& dst, IDSImage* source, const RECT& src) {
    int height = src.bottom - src.top;
    int width = src.right - src.left;
    if (source->HasPalette() && HasPalette()) {
        uchar indices[256];
        int count = source->paletteEntries;
        for (int i = 0; i < count; ++i)
            indices[i] = static_cast<uchar>(FindNearestPaletteIndex(source->GetPaletteEntry(i)));
        for (int y = 0; y < height; ++y)
            for (int x = 0; x < width; ++x)
                WritePixel(dst.left + x, dst.top + y, indices[source->ReadPixel(src.left + x, src.top + y)]);
    } else {
        for (int y = 0; y < height; ++y)
            for (int x = 0; x < width; ++x)
                WriteColor(dst.left + x, dst.top + y, source->ReadColor(src.left + x, src.top + y));
    }
}
// !FUNC 0x00436770 END

// !FUNC 0x004368d0 BEGIN
/* 4368D0-436C60 00390 */
void IDSImage::BlitDispatch(const RECT* destination, Raster* source, const RECT* sourceBounds, const uint* options) {
    const uchar* maskPlane = source->mask.get();
    CDSRect dst = BlitBounds(destination, dimensions);
    CDSRect src = BlitBounds(sourceBounds, source->dimensions);
    if (dst.IsEmpty() || src.IsEmpty() ||
        RectWidth(src) != RectWidth(dst) || RectHeight(src) != RectHeight(dst))
        return;

    // Intersect in each image's coordinates, then clip both to their common area.
    int x = dst.left - src.left;
    int y = dst.top - src.top;
    if (src.Intersect(source->clip).IsEmpty() || dst.Intersect(clip).IsEmpty())
        return;
    TranslateRect(src, x, y);
    if (src.Intersect(dst).IsEmpty())
        return;
    dst = src;
    TranslateRect(src, -x, -y);

    enum { OverrideKey = 1, OverrideOpacity = 4, OverridePalette = 8,
           ForceFallback = 0x10, OverrideMask = 0x20 };
    int key = source->transparent;
    int pair = source->format * CDSRasterBlit::FormatCount + format;
    uint alpha = source->opacity * 0x10101;
    const void* palette = source->GetPaletteBuffer();
    bool fallback = false;
    if (options || key != -1 || alpha != 0xffffff || maskPlane) {
        if (options) {
            if (options[0] & OverrideKey)
                key = options[2];
            if (options[0] & OverrideOpacity)
                alpha = options[1];
            if (options[0] & OverridePalette)
                palette = reinterpret_cast<const void*>(options[4]);
            if (options[0] & ForceFallback)
                fallback = true;
            if (options[0] & OverrideMask)
                maskPlane = reinterpret_cast<const uchar*>(options[3]);
        }

        if (!fallback) {
            if (alpha != 0xffffff) {
                if (!alpha)
                    return;
                if (maskPlane && CDSRasterBlit::maskOpacity[pair]) {
                    CDSRasterBlit::maskOpacity[pair](&dst, &src, GetColorPlane(), source->GetColorPlane(),
                        source->stride, stride, palette, key, maskPlane, source->dimensions.x, alpha);
                    return;
                }
                if (CDSRasterBlit::opacity[pair]) {
                    CDSRasterBlit::opacity[pair](&dst, &src, GetColorPlane(), source->GetColorPlane(),
                        source->stride, stride, palette, key, alpha);
                    return;
                }
            }
            if (maskPlane && CDSRasterBlit::mask[pair]) {
                CDSRasterBlit::mask[pair](&dst, &src, GetColorPlane(), source->GetColorPlane(),
                    source->stride, stride, palette, key, maskPlane, source->dimensions.x);
                return;
            }
            if (key != -1 && CDSRasterBlit::keyed[pair]) {
                CDSRasterBlit::keyed[pair](&dst, &src, GetColorPlane(), source->GetColorPlane(),
                    source->stride, stride, palette, key);
                return;
            }
        }
    }

    if (CDSRasterBlit::opaque[pair] && !fallback) {
        CDSRasterBlit::opaque[pair](&dst, &src, GetColorPlane(), source->GetColorPlane(),
            source->stride, stride, palette, GetPaletteBuffer());
    } else {
        BlitOpaqueFallback(dst, source, src);
    }
}
// !FUNC 0x004368d0 END

// !FUNC 0x00436c60 BEGIN
/* 436C60-436D1E 000BE */
void CDSImage::Serialize(IDSStream* stream) {
    bool hasMask = mask.get() != 0;
    stream->WriteBytes(&dimensions.x, sizeof(dimensions.x) + sizeof(dimensions.y));
    stream->WriteBytes(&format, sizeof(format));
    stream->WriteBytes(&stride, sizeof(stride));
    stream->WriteBytes(&transparent, sizeof(transparent));
    stream->WriteBytes(&opacity, sizeof(opacity));
    stream->WriteBytes(&paletteEntries, sizeof(paletteEntries));
    stream->WriteBytes(&hasMask, sizeof(hasMask));
    stream->WriteBytes(pixels.get(), ComputeBufferSize(0));
    if (hasMask)
        stream->WriteBytes(mask.get(), GetMaskSize());
}
// !FUNC 0x00436c60 END

// !FUNC 0x00436d50 BEGIN
/* 436D50-436D87 00037 */
void IDSImage::FreeBuffers() {
    pixels.clear();
    mask.clear();
}
// !FUNC 0x00436d50 END

// !FUNC 0x00436d90 BEGIN
/* 436D90-436E0A 0007A */
void IDSImage::BindFromSurfaceDesc(const DrawSurfaceDesc& desc) {
    FreeBuffers();
    dimensions.x = desc.width;
    dimensions.y = desc.height;
    format = MapBitCountToFormat(desc.bitCount);
    paletteEntries = DAT_004b0030[format];
    stride = desc.pitch;
    transparent = -1;
    opacity = 0xff;
    ResetClip();

    uchar* surface = desc.pixels;
    if (pixels.get())
        DAT_004b7c94.Free(pixels.get());
    pixels.data = surface;
}
// !FUNC 0x00436d90 END

// !FUNC 0x00436e10 BEGIN
/* 436E10-436E3B 0002B */
void IDSImage::SetBlitMask(uchar* plane) {
    if (mask.get())
        DAT_004b7c94.Free(mask.get());
    mask.data = plane;
}
// !FUNC 0x00436e10 END

// !FUNC 0x00436e40 BEGIN
/* 436E40-436E73 00033 */
void IDSImage::NotifyDirtyRect(const RECT* area, uint flags) {
    for (int i = subscribers.size; i; )
        SubscriberAt(--i)->OnDirty(this, area, flags);
}
// !FUNC 0x00436e40 END

// !FUNC 0x00436e80 BEGIN
/* 436E80-436EAD 0002D */
void IDSImage::NotifyMove(const Point* delta) {
    for (int i = subscribers.size; i; )
        SubscriberAt(--i)->OnMove(this, delta);
}
// !FUNC 0x00436e80 END

// !FUNC 0x00436eb0 BEGIN
/* 436EB0-436EE4 00034 */
void IDSImage::NotifyRegionList(int length, const Region* regions) {
    for (int i = subscribers.size; i; )
        SubscriberAt(--i)->OnRegions(this, length, regions);
}
// !FUNC 0x00436eb0 END

// !FUNC 0x00436ef0 BEGIN
/* 436EF0-436F1D 0002D */
void IDSImage::BroadcastFrameTimeHint(ushort time) {
    for (int i = subscribers.size; i; )
        SubscriberAt(--i)->OnFrameTime(this, time);
}
// !FUNC 0x00436ef0 END

// !FUNC 0x00436f40 BEGIN
/* 436F40-436FEE 000AE */
void IDSImage::CDSImage_Allocate(int w, int h, int type, char packed, int colors) {
    FreeBuffers();
    paletteEntries = colors == -1 ? DAT_004b0030[type] : colors;
    dimensions.Set(w, h);
    format = type;
    stride = (DAT_004b0050[type] * w + 7) / 8;
    if (!packed)
        stride = (stride + 3) & ~3;

    pixels.allocate(ComputeAllocationSize());
    transparent = -1;
    opacity = 0xff;
    ResetClip();
}
// !FUNC 0x00436f40 END

// !FUNC 0x00436ff0 BEGIN
/* 436FF0-437025 00035 */
void IDSImage::AllocMaskPlane() {
    mask.allocate(GetMaskSize());
}
// !FUNC 0x00436ff0 END

// !FUNC 0x00437030 BEGIN
/* 437030-437079 00049 */
void IDSImage::CopyMaskPlane(uchar* source) {
    uint bytes = GetMaskSize();
    mask.allocate(bytes);
    memcpy(mask.get(), source, bytes);
}
// !FUNC 0x00437030 END

// !FUNC 0x00437080 BEGIN
/* 437080-4370AA 0002A */
void IDSImage::NotifyDirtyAll() {
    RECT rect;
    rect.left = 0;
    rect.top = 0;
    rect.right = dimensions.x;
    rect.bottom = dimensions.y;
    NotifyDirtyRect(&rect, 1);
}
// !FUNC 0x00437080 END

// !FUNC 0x004370b0 BEGIN
/* 4370B0-437152 000A2 */
void IDSImage::NotifySubscribersOnTrackSwitch(IDSImage* replacement) {
    // SetImage detaches the observer from this image during the callback.
    CDynPtrArray snapshot;
    snapshot.AssignFromDesc(subscribers);
    if (snapshot.size) {
        TrackSwitchNotification event = BeginTrackSwitch(snapshot, this, replacement);
        do {
            event.NotifyNext();
        } while (event.remaining);
    }
}
// !FUNC 0x004370b0 END

// !FUNC 0x00437160 BEGIN
/* 437160-437285 00125 */
void CDSImage::Deserialize(IDSStream* stream) {
    FreeBuffers();
    bool hasMask;
    stream->ReadBytes(&dimensions.x, sizeof(dimensions));
    stream->ReadBytes(&format, sizeof(format));
    stream->ReadBytes(&stride, sizeof(stride));
    stream->ReadBytes(&transparent, sizeof(transparent));
    stream->ReadBytes(&opacity, sizeof(opacity));
    stream->ReadBytes(&paletteEntries, sizeof(paletteEntries));
    stream->ReadBytes(&hasMask, sizeof(hasMask));

    ResetClip();
    pixels.allocate(ComputeAllocationSize());
    stream->ReadBytes(pixels.get(), ComputeBufferSize(0));
    if (hasMask) {
        uint bytes = GetMaskSize();
        mask.allocate(bytes);
        stream->ReadBytes(mask.get(), bytes);
    }
}
// !FUNC 0x00437160 END
