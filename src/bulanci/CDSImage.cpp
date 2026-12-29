#include "CDSImage.h"
#include "ODSImage.h"
#include "CDSAllocator.h"
#include "CDSBitmapHeaders.h"
#include "IDSStream.h"
#include <string.h>
#include "CDSBlit.h"
#include "CDSBackBuffer.h"
#include "CDSRect.h"
#include <stdlib.h>

int imageColorCounts[CDSRasterBlit::FormatCount] = {
    2, 4, 16, 256, 65536, 16777216, 16777216, -1
};
uint imageBitsPerPixel[CDSRasterBlit::FormatCount] = {
    1, 2, 4, 8, 16, 24, 32, 0
};

struct PixelOps {
    uint (__cdecl *read)(int x, int y, int stride, const void* plane);
    void (__cdecl *write)(int x, int y, uint color, int stride, void* plane);

#if defined(_MSC_VER) && defined(_M_IX86)
#define PIXEL_ROW(ptr)                                     \
    __asm { mov ptr, plane }                               \
    __asm { mov eax, y }                                   \
    __asm { imul eax, stride }                             \
    __asm { add ptr, eax }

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

PixelOps pixelFormatOps[CDSRasterBlit::FormatCount] = {
    {PixelOps::ReadPacked<1>, PixelOps::WritePacked<1>},
    {PixelOps::ReadPacked<2>, PixelOps::WritePacked<2>},
    {PixelOps::ReadPacked<4>, PixelOps::WritePacked<4>},
    {PixelOps::ReadBytes<1>, PixelOps::WriteBytes<1>},
    {PixelOps::ReadBytes<2>, PixelOps::WriteBytes<2>},
    {PixelOps::ReadBytes<3>, PixelOps::WriteBytes<3>},
    {PixelOps::ReadBytes<4>, PixelOps::WriteBytes<4>},
    {NULL, NULL}
};

static inline CDSRect BlitBounds(const RECT* area, const IDSImage::Point& size) {
    if (!area)
        return CDSRect(0, 0, size.x, size.y);
    return CDSRect(area->left, area->top, area->right, area->bottom);
}

static inline int RectWidth(const RECT& area) { return area.right - area.left; }
static inline int RectHeight(const RECT& area) { return area.bottom - area.top; }

static inline uint PackedStride(int width, int format) {
    return (imageBitsPerPixel[format] * width + 7) / 8;
}

namespace {
    struct TrackSwitchNotification {
        IDSImage* from;
        IDSImage* to;
        void* const* observers;
        int remaining;

        void NotifyNext() {
            static_cast<ODSImage*>(observers[--remaining])->OnTrackSwitch(from, to);
        }
    };

    inline TrackSwitchNotification BeginTrackSwitch(
            const CDynPtrArray& snapshot, IDSImage* from, IDSImage* to) {
        TrackSwitchNotification event = {from, to, snapshot.entries, snapshot.size};
        return event;
    }
}

template uint PixelOps::ReadPacked<1>(int, int, int, const void*);

template uint PixelOps::ReadPacked<2>(int, int, int, const void*);

template uint PixelOps::ReadPacked<4>(int, int, int, const void*);

template uint PixelOps::ReadBytes<1>(int, int, int, const void*);

template uint PixelOps::ReadBytes<2>(int, int, int, const void*);

template uint PixelOps::ReadBytes<3>(int, int, int, const void*);

template uint PixelOps::ReadBytes<4>(int, int, int, const void*);

template void PixelOps::WritePacked<1>(int, int, uint, int, void*);

template void PixelOps::WritePacked<2>(int, int, uint, int, void*);

template void PixelOps::WritePacked<4>(int, int, uint, int, void*);

template void PixelOps::WriteBytes<1>(int, int, uint, int, void*);

template void PixelOps::WriteBytes<2>(int, int, uint, int, void*);

template void PixelOps::WriteBytes<3>(int, int, uint, int, void*);

template void PixelOps::WriteBytes<4>(int, int, uint, int, void*);

CDSClassRegistry imageInterfaceType(IDSImage::InterfaceId);

ClassRegEntry imageClass(CDSImage::ClassId, &objectClass, CDSImage::CreateObject);

CDSInterfaceLink imageInterface(&imageClass, &imageInterfaceType,
    CastClassInterface<CDSImage, IDSImage>);

CDSInterfaceLink imageReferenced(&imageClass, &referencedInterface,
    CastClassInterface<CDSImage, IDSReferenced>);

CDSInterfaceLink imageStreamable(&imageClass, &streamableInterface,
    CastClassInterface<CDSImage, IDSStreamable>);

CDSInterfaceLink imageResource(&imageClass, &resourceInterface,
    CastClassInterface<CDSImage, IDSResource>);

void* CDSImage::CreateObject() {
    return new CDSImage;
}

void CDSImage::RasterRef::Clear() {
    *this = NULL;
}

CDSImage::CDSImage(const Point& size, int type, char packed) : IDSImage(size, type, packed) {}

CDSObject* CDSImage::GetOwner() {
    return this;
}

CDSClassRegistry* IDSImage::GetInterfaceTypeInfo() {
    return &imageInterfaceType;
}

ClassRegEntry* CDSImage::GetObjectClassTable() {
    return &imageClass;
}

void CDSImage::ReleaseObject() {
    ReleaseRef();
}

int CDSColor::ColorDistanceL1(CDSColor color) const {
    return abs(color.red - red) + abs(color.green - green) + abs(color.blue - blue);
}

int IDSImage::MapBitCountToFormat(int bitCount) {
    switch (bitCount) {
    case 1:  return CDSRasterBlit::Indexed1;
    case 2:  return CDSRasterBlit::Indexed2;
    case 4:  return CDSRasterBlit::Indexed4;
    case 8:  return CDSRasterBlit::Indexed8;
    case 16: return CDSRasterBlit::RGB565;
    case 24: return CDSRasterBlit::BGR24;
    case 32: return CDSRasterBlit::BGRA32;
    default: return CDSRasterBlit::InvalidFormat;
    }
}

int IDSImage::ComputeBufferSize(char omitPalette) {
    if (paletteEntries && format <= CDSRasterBlit::Indexed8)
        return stride * dimensions.y + (omitPalette ? 0 : paletteEntries * sizeof(CDSColor));
    return stride * dimensions.y;
}

IDSImage::IDSImage(const Point& size, int type, char packed) {
    CDSImage_Allocate(size.x, size.y, type, packed, DefaultColorCount);
}

IDSImage::~IDSImage() {
    FreeBuffers();
}

bool IDSImage::CDSBmpImage_ValidateStride(char packed) {
    if (packed)
        return PackedStride(dimensions.x, format) == stride;
    return (stride & (sizeof(DWORD) - 1)) == 0;
}

void IDSImage::CDSBmpImage_FillBitmapInfoHeader(BITMAPINFOHEADER* out) {
    int colors = 0;
    if (HasPalette())
        colors = paletteEntries;
    out->biSize = sizeof(*out);
    out->biBitCount = static_cast<WORD>(imageBitsPerPixel[format]);
    out->biClrImportant = 0;
    out->biClrUsed = paletteEntries == colors ? 0 : colors;
    out->biCompression = BI_RGB;
    out->biHeight = dimensions.y;
    out->biWidth = dimensions.x;
    out->biPlanes = 1;
    out->biSizeImage = stride * dimensions.y;
    out->biXPelsPerMeter = 0;
    out->biYPelsPerMeter = 0;
}

void* IDSImage::GetPaletteBuffer() {
    if (pixels.get() && HasPalette())
        return pixels.get();
    return NULL;
}

void* IDSImage::GetColorPlane() {
    if (!pixels.get())
        return NULL;
    if (HasPalette())
        return pixels.get() + paletteEntries * sizeof(CDSColor);
    return pixels.get();
}

CDSColor IDSImage::GetPaletteEntry(int index) {
    return static_cast<CDSColor*>(GetPaletteBuffer())[index];
}

uint IDSImage::ReadPixel(int x, int y) {
    return pixelFormatOps[format].read(x, y, stride, GetColorPlane());
}

bool IDSImage::WritePixel(int x, int y, uint pixel) {
    pixelFormatOps[format].write(x, y, pixel, stride, GetColorPlane());
    return true;
}

CDSColor IDSImage::ReadColor(int x, int y) {
    uint pixel = pixelFormatOps[format].read(x, y, stride, GetColorPlane());
    return HasPalette() ? GetPaletteEntry(pixel) : CDSColor(pixel);
}

int IDSImage::FindNearestPaletteIndex(CDSColor color) {
    int index = paletteEntries;
    int bestDistance = 1000;
    int bestIndex = -1;
    const CDSColor* palette = static_cast<const CDSColor*>(GetPaletteBuffer());
    while (index) {
        --index;
        const int distance = color.ColorDistanceL1(palette[index]);
        if (distance < bestDistance) {
            if (!distance)
                return index;
            bestIndex = index;
            bestDistance = distance;
        }
    }
    return bestIndex;
}

bool IDSImage::WriteColor(int x, int y, CDSColor color) {
    if (HasPalette()) {
        int index = FindNearestPaletteIndex(color);
        pixelFormatOps[format].write(x, y, index, stride, GetColorPlane());
    } else {
        pixelFormatOps[format].write(x, y, color.value, stride, GetColorPlane());
    }
    return true;
}

uint IDSImage::ComputeAllocationSize() {
    const uint alignment = 12;
    return (ComputeBufferSize(false) + alignment - 1) / alignment * alignment;
}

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
    case CDSRasterBlit::RGB565:
        CDSBlit::FillSpan16(x, y, endX, GetColorPlane(), stride, color, alpha);
        break;
    case CDSRasterBlit::BGR24:
        CDSBlit::FillSpan24(x, y, endX, GetColorPlane(), stride, color, alpha);
        break;
    case CDSRasterBlit::BGRA32:
        CDSBlit::FillSpan32(x, y, endX, GetColorPlane(), stride, color, alpha);
        break;
    default:
        for (; x < endX; ++x)
            pixelFormatOps[format].write(x, y, color, stride, GetColorPlane());
    }
}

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
    case CDSRasterBlit::RGB565:
        CDSBlit::FillColumn16(x, y, endY, GetColorPlane(), stride, color, alpha);
        break;
    case CDSRasterBlit::BGR24:
        CDSBlit::FillColumn24(x, y, endY, GetColorPlane(), stride, color, alpha);
        break;
    case CDSRasterBlit::BGRA32:
        CDSBlit::FillColumn32(x, y, endY, GetColorPlane(), stride, color, alpha);
        break;
    default:
        for (; y < endY; ++y)
            pixelFormatOps[format].write(x, y, color, stride, GetColorPlane());
    }
}

void IDSImage::DrawRectOutline(const RECT* area, uint color, int alpha) {
    CDSRect rect(area, dimensions);

    DrawHorizontalLine(rect.left, rect.top, rect.right, color, alpha);
    if (rect.top + 1 < rect.bottom) {
        DrawHorizontalLine(rect.left, rect.bottom - 1, rect.right, color, alpha);
        if (rect.top + 2 < rect.bottom) {
            DrawVerticalLine(rect.left, rect.top + 1, rect.bottom - 1, color, alpha);
            DrawVerticalLine(rect.right - 1, rect.top + 1, rect.bottom - 1, color, alpha);
        }
    }
}

void IDSImage::FillRect(const RECT* area, uint color, int alpha) {
    CDSRect rect(area, dimensions);
    rect.Intersect(clip);
    if (rect.IsEmpty())
        return;
    switch (format) {
    case CDSRasterBlit::RGB565:
        CDSBlit::FillRect16(&rect, GetColorPlane(), stride, color, alpha);
        break;
    case CDSRasterBlit::BGR24:
        CDSBlit::FillRect24(&rect, GetColorPlane(), stride, color, alpha);
        break;
    case CDSRasterBlit::BGRA32:
        CDSBlit::FillRect32(&rect, GetColorPlane(), stride, color, alpha);
        break;
    default:
        for (int y = rect.top; y < rect.bottom; ++y)
            for (int x = rect.left; x < rect.right; ++x)
                pixelFormatOps[format].write(x, y, color, stride, GetColorPlane());
    }
}

void IDSImage::ClearBufferPointers() {
    pixels.detach();
    mask.detach();
}

void IDSImage::ClearMaskPointer() {
    mask.detach();
}

void IDSImage::BlitOpaqueFallback(const RECT& dst, IDSImage* source, const RECT& src) {
    const int height = RectHeight(src);
    const int width = RectWidth(src);
    if (source->HasPalette() && HasPalette()) {
        uchar indices[CDSRasterBlit::MaxPaletteEntries];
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

void IDSImage::BlitDispatch(const RECT* destination, Raster* source, const RECT* sourceBounds, const uint* options) {
    const uchar* maskPlane = source->mask.get();
    CDSRect dst = BlitBounds(destination, dimensions);
    CDSRect src = BlitBounds(sourceBounds, source->dimensions);
    if (dst.IsEmpty() || src.IsEmpty() ||
        RectWidth(src) != RectWidth(dst) || RectHeight(src) != RectHeight(dst))
        return;

    const int offsetX = dst.left - src.left;
    const int offsetY = dst.top - src.top;
    if (src.Intersect(source->clip).IsEmpty() || dst.Intersect(clip).IsEmpty())
        return;
    src.Offset(offsetX, offsetY);
    if (src.Intersect(dst).IsEmpty())
        return;
    dst = src;
    src.Offset(-offsetX, -offsetY);

    enum { OverrideKey = 1, OverrideOpacity = 4, OverridePalette = 8,
           ForceFallback = 0x10, OverrideMask = 0x20 };
    int key = source->colorKey;
    const int pair = CDSRasterBlit::TableIndex(source->format, format);
    uint alpha = source->opacity * 0x10101;
    const void* palette = source->GetPaletteBuffer();
    bool fallback = false;
    if (options || key != NoColorKey || alpha != CDSRasterBlit::FullOpacity || maskPlane) {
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
            if (alpha != CDSRasterBlit::FullOpacity) {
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
            if (key != NoColorKey && CDSRasterBlit::keyed[pair]) {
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

void CDSImage::Serialize(IDSStream* stream) {
    bool hasMask = mask.get() != NULL;
    stream->WriteBytes(&dimensions, sizeof(dimensions));
    stream->WriteBytes(&format, sizeof(format));
    stream->WriteBytes(&stride, sizeof(stride));
    stream->WriteBytes(&colorKey, sizeof(colorKey));
    stream->WriteBytes(&opacity, sizeof(opacity));
    stream->WriteBytes(&paletteEntries, sizeof(paletteEntries));
    stream->WriteBytes(&hasMask, sizeof(hasMask));
    stream->WriteBytes(pixels.get(), ComputeBufferSize(false));
    if (hasMask)
        stream->WriteBytes(mask.get(), GetMaskSize());
}

void IDSImage::FreeBuffers() {
    pixels.clear();
    mask.clear();
}

void IDSImage::BindFromSurfaceDesc(const DDSURFACEDESC& desc) {
    FreeBuffers();
    dimensions.x = desc.dwWidth;
    dimensions.y = desc.dwHeight;
    format = MapBitCountToFormat(desc.ddpfPixelFormat.dwRGBBitCount);
    paletteEntries = imageColorCounts[format];
    stride = desc.lPitch;
    colorKey = NoColorKey;
    opacity = 255;
    ResetClip();

    pixels.reset(static_cast<uchar*>(desc.lpSurface));
}

void IDSImage::SetBlitMask(uchar* plane) {
    mask.reset(plane);
}

void IDSImage::NotifyDirtyRect(const RECT* areas, uint count) {
    for (int i = subscribers.size; i; )
        SubscriberAt(--i)->OnDirty(this, areas, count);
}

void IDSImage::NotifyMove(const Point* delta) {
    for (int i = subscribers.size; i; )
        SubscriberAt(--i)->OnMove(this, delta);
}

void IDSImage::NotifyRegionList(int count, const Region* regions) {
    for (int i = subscribers.size; i; )
        SubscriberAt(--i)->OnRegions(this, count, regions);
}

void IDSImage::BroadcastFrameTimeHint(ushort time) {
    for (int i = subscribers.size; i; )
        SubscriberAt(--i)->OnFrameTime(this, time);
}

void IDSImage::CDSImage_Allocate(int width, int height, int type, char packed, int colors) {
    FreeBuffers();
    paletteEntries = colors == DefaultColorCount ? imageColorCounts[type] : colors;
    dimensions.Set(width, height);
    format = type;
    stride = PackedStride(width, type);
    if (!packed)
        stride = (stride + sizeof(DWORD) - 1) & ~(sizeof(DWORD) - 1);

    pixels.allocate(ComputeAllocationSize());
    colorKey = NoColorKey;
    opacity = 255;
    ResetClip();
}

void IDSImage::AllocMaskPlane() {
    mask.allocate(GetMaskSize());
}

void IDSImage::CopyMaskPlane(uchar* source) {
    uint bytes = GetMaskSize();
    mask.allocate(bytes);
    memcpy(mask.get(), source, bytes);
}

void IDSImage::NotifyDirtyAll() {
    CDSRect bounds(0, 0, dimensions.x, dimensions.y);
    NotifyDirtyRect(&bounds, 1);
}

void IDSImage::NotifySubscribersOnTrackSwitch(IDSImage* replacement) {
    CDynPtrArray snapshot;
    snapshot.AssignFromDesc(subscribers);
    if (snapshot.size) {
        TrackSwitchNotification event = BeginTrackSwitch(snapshot, this, replacement);
        do {
            event.NotifyNext();
        } while (event.remaining);
    }
}

void CDSImage::Deserialize(IDSStream* stream) {
    FreeBuffers();
    bool hasMask;
    stream->ReadBytes(&dimensions, sizeof(dimensions));
    stream->ReadBytes(&format, sizeof(format));
    stream->ReadBytes(&stride, sizeof(stride));
    stream->ReadBytes(&colorKey, sizeof(colorKey));
    stream->ReadBytes(&opacity, sizeof(opacity));
    stream->ReadBytes(&paletteEntries, sizeof(paletteEntries));
    stream->ReadBytes(&hasMask, sizeof(hasMask));

    ResetClip();
    pixels.allocate(ComputeAllocationSize());
    stream->ReadBytes(pixels.get(), ComputeBufferSize(false));
    if (hasMask) {
        uint bytes = GetMaskSize();
        mask.allocate(bytes);
        stream->ReadBytes(mask.get(), bytes);
    }
}
