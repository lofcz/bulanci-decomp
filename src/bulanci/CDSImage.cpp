#include "CDSImage.h"
#include "ODSImage.h"
#include "CDSBitmapHeaders.h"
#include "IDSStream.h"
#include "CDSBlit.h"
#include <stdlib.h>
#include <string.h>

int CDSRasterBlit::colorCounts[CDSRasterBlit::FormatCount] = {
    2, 4, 16, 256, 1 << 16, 1 << 24, 1 << 24, -1
};
uint CDSRasterBlit::bitsPerPixel[CDSRasterBlit::FormatCount] = {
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
        lastIndex = CHAR_BIT / Bits - 1,                   \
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
        using namespace BlitColor;
        BYTE_PIXEL(esi)
        if (Bytes == 4) {
            __asm mov eax, [esi]
        } else {
            __asm xor eax, eax
            if (Bytes == 3) {
                __asm mov al, [esi + Red]
                __asm shl eax, RedShift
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
        using namespace BlitColor;
        BYTE_PIXEL(edi)
        __asm mov eax, color
        if (Bytes == 4) {
            __asm mov [edi], eax
        } else if (Bytes == 1) {
            __asm mov [edi], al
        } else {
            __asm mov [edi], ax
            if (Bytes == 3) {
                __asm shr eax, RedShift
                __asm mov [edi + Red], al
            }
        }
    }

#undef BYTE_PIXEL
#undef PACKED_PIXEL
#undef PIXEL_ROW
#else
    template<uint Bits>
    static uint ReadPacked(int x, int y, int stride, const void* plane) {
        const uint perByte = CHAR_BIT / Bits;
        const uint shift = (perByte - 1 - x % perByte) * Bits;
        const uchar* row = static_cast<const uchar*>(plane) + y * stride;
        return (row[x / perByte] >> shift) & ((1u << Bits) - 1);
    }

    template<uint Bits>
    static void WritePacked(int x, int y, uint color, int stride, void* plane) {
        const uint perByte = CHAR_BIT / Bits;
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
            value |= static_cast<uint>(pixel[i]) << (CHAR_BIT * i);
        return value;
    }

    template<uint Bytes>
    static void WriteBytes(int x, int y, uint color, int stride, void* plane) {
        uchar* pixel = static_cast<uchar*>(plane) + y * stride + x * Bytes;
        for (uint i = 0; i < Bytes; ++i)
            pixel[i] = static_cast<uchar>(color >> (CHAR_BIT * i));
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
    return CDSRect(*area);
}

static inline uint PackedStride(int width, CDSRasterBlit::Format format) {
    const uint bits = CDSRasterBlit::bitsPerPixel[format] * width;
    return (bits + CHAR_BIT - 1) / CHAR_BIT;
}

namespace {
    struct TrackSwitchNotification {
        IDSImage* from;
        IDSImage* to;
        void* const* observers;
        int remaining;

        void NotifyNext() { static_cast<ODSImage*>(observers[--remaining])->OnTrackSwitch(from, to); }
    };

    inline TrackSwitchNotification BeginTrackSwitch(
        const CDynPtrArray& snapshot, IDSImage* from, IDSImage* to) {
        TrackSwitchNotification event = { from, to, snapshot.entries, snapshot.size };
        return event;
    }
}

CDSClassRegistry IDSImage::interfaceInfo(InterfaceId);

ClassRegEntry CDSImage::classInfo(ClassId, &CDSObject::classInfo, CreateObject);

CDSInterfaceLink CDSImage::imageLink(&classInfo, &IDSImage::interfaceInfo,
    CastClassInterface<CDSImage, IDSImage>);

CDSInterfaceLink CDSImage::referencedLink(&classInfo, &IDSReferenced::interfaceInfo,
    CastClassInterface<CDSImage, IDSReferenced>);

CDSInterfaceLink CDSImage::streamableLink(&classInfo, &IDSStreamable::interfaceInfo,
    CastClassInterface<CDSImage, IDSStreamable>);

CDSInterfaceLink CDSImage::resourceLink(&classInfo, &IDSResource::interfaceInfo,
    CastClassInterface<CDSImage, IDSResource>);

void* CDSImage::CreateObject() {
    return new CDSImage;
}

void CDSImage::RasterRef::Clear() {
    *this = NULL;
}

CDSImage::CDSImage(const Point& size, CDSRasterBlit::Format type, bool packed)
    : IDSImage(size, type, packed) {}

CDSObject* CDSImage::GetOwner() {
    return this;
}

CDSClassRegistry* IDSImage::GetInterfaceTypeInfo() {
    return &interfaceInfo;
}

ClassRegEntry* CDSImage::GetObjectClassTable() {
    return &classInfo;
}

void CDSImage::ReleaseObject() {
    ReleaseRef();
}

int CDSColor::ColorDistanceL1(CDSColor color) const {
    return abs(color.red - red) + abs(color.green - green) + abs(color.blue - blue);
}

CDSRasterBlit::Format IDSImage::MapBitCountToFormat(int bitCount) {
    switch (bitCount) {
    case 1:
        return CDSRasterBlit::Indexed1;
    case 2:
        return CDSRasterBlit::Indexed2;
    case 4:
        return CDSRasterBlit::Indexed4;
    case 8:
        return CDSRasterBlit::Indexed8;
    case 16:
        return CDSRasterBlit::RGB565;
    case 24:
        return CDSRasterBlit::BGR24;
    case 32:
        return CDSRasterBlit::BGRA32;
    default:
        return CDSRasterBlit::InvalidFormat;
    }
}

int IDSImage::ComputeBufferSize(bool omitPalette) {
    if (colorCount && format <= CDSRasterBlit::Indexed8)
        return stride * dimensions.y + (omitPalette ? 0 : colorCount * sizeof(CDSColor));
    return stride * dimensions.y;
}

IDSImage::IDSImage(const Point& size, CDSRasterBlit::Format type, bool packed) {
    Allocate(size.x, size.y, type, packed, DefaultColorCount);
}

IDSImage::~IDSImage() {
    FreeBuffers();
}

bool IDSImage::ValidateStride(bool packed) {
    if (packed)
        return PackedStride(dimensions.x, format) == stride;
    return (stride & (sizeof(DWORD) - 1)) == 0;
}

void IDSImage::FillBitmapInfoHeader(BITMAPINFOHEADER* out) {
    int paletteSize = 0;
    if (HasPalette())
        paletteSize = colorCount;
    out->biSize = sizeof(*out);
    out->biBitCount = static_cast<WORD>(CDSRasterBlit::bitsPerPixel[format]);
    out->biClrImportant = 0;
    out->biClrUsed = colorCount == paletteSize ? 0 : paletteSize;
    out->biCompression = BI_RGB;
    out->biHeight = dimensions.y;
    out->biWidth = dimensions.x;
    out->biPlanes = 1;
    out->biSizeImage = stride * dimensions.y;
    out->biXPelsPerMeter = 0;
    out->biYPelsPerMeter = 0;
}

uint* IDSImage::GetPaletteEntries() {
    uchar* data = pixels.get();
    if (data && HasPalette())
        return reinterpret_cast<uint*>(data);
    return NULL;
}

uchar* IDSImage::GetColorPlane() {
    uchar* data = pixels.get();
    if (!data)
        return NULL;
    if (HasPalette())
        return data + colorCount * sizeof(CDSColor);
    return data;
}

CDSColor IDSImage::GetPaletteEntry(int index) {
    return GetPaletteEntries()[index];
}

uint IDSImage::ReadPixel(int x, int y) {
    return pixelFormatOps[format].read(x, y, stride, GetColorPlane());
}

bool IDSImage::WritePixel(int x, int y, uint pixel) {
    pixelFormatOps[format].write(x, y, pixel, stride, GetColorPlane());
    return true;
}

CDSColor IDSImage::ReadColor(int x, int y) {
    const uint pixel = pixelFormatOps[format].read(x, y, stride, GetColorPlane());
    return HasPalette() ? GetPaletteEntry(pixel) : CDSColor(pixel);
}

int IDSImage::FindNearestPaletteIndex(CDSColor color) {
    enum { NoMatchDistance = 1000 };
    C_ASSERT(NoMatchDistance > 3 * UCHAR_MAX);
    int index = colorCount;
    int bestDistance = NoMatchDistance;
    int bestIndex = -1;
    const uint* palette = GetPaletteEntries();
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
        const int index = FindNearestPaletteIndex(color);
        pixelFormatOps[format].write(x, y, index, stride, GetColorPlane());
    } else {
        pixelFormatOps[format].write(x, y, color.value, stride, GetColorPlane());
    }
    return true;
}

uint IDSImage::ComputeAllocationSize() {
    const uint alignment = 12;
    return (ComputeBufferSize() + alignment - 1) / alignment * alignment;
}

static inline bool ClipSpan(int& start, int& end, const long& lower, const long& upper) {
    if (start > end) {
        const int first = start;
        start = end;
        end = first;
    }
    start = start > lower ? start : lower;
    end = end > upper ? upper : end;
    return start < end;
}

void IDSImage::DrawHorizontalLine(int x, int y, int endX, uint color, int alpha) {
    if (y < clip.top || y >= clip.bottom)
        return;
    if (!ClipSpan(x, endX, clip.left, clip.right))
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
    if (!ClipSpan(y, endY, clip.top, clip.bottom))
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
    const int height = src.bottom - src.top;
    const int width = src.right - src.left;
    if (source->HasPalette() && HasPalette()) {
        uchar paletteMap[CDSRasterBlit::MaxPaletteEntries];
        const int count = source->colorCount;
        for (int i = 0; i < count; ++i)
            paletteMap[i] = static_cast<uchar>(FindNearestPaletteIndex(source->GetPaletteEntry(i)));
        for (int y = 0; y < height; ++y)
            for (int x = 0; x < width; ++x)
                WritePixel(
                    dst.left + x, dst.top + y, paletteMap[source->ReadPixel(src.left + x, src.top + y)]);
    } else {
        for (int y = 0; y < height; ++y)
            for (int x = 0; x < width; ++x)
                WriteColor(dst.left + x, dst.top + y, source->ReadColor(src.left + x, src.top + y));
    }
}

void IDSImage::BlitDispatch(const RECT* destination, Raster* source, const RECT* sourceBounds,
                            const BlitOptions* options) {
    const uchar* maskPlane = source->mask.get();
    CDSRect dst = BlitBounds(destination, dimensions);
    CDSRect src = BlitBounds(sourceBounds, source->dimensions);
    if (dst.IsEmpty() || src.IsEmpty() || src.Width() != dst.Width() || src.Height() != dst.Height())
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

    int key = source->colorKey;
    const int formatPair = CDSRasterBlit::TableIndex(source->format, format);
    uint alpha = source->opacity * (CDSRasterBlit::FullOpacity / UCHAR_MAX);
    const uint* palette = source->GetPaletteEntries();
    bool forceFallback = false;
    if (options || key != NoColorKey || alpha != CDSRasterBlit::FullOpacity || maskPlane) {
        if (options) {
            if (options->flags & BlitOptions::OverrideKey)
                key = options->colorKey;
            if (options->flags & BlitOptions::OverrideOpacity)
                alpha = options->opacity;
            if (options->flags & BlitOptions::OverridePalette)
                palette = options->palette;
            if (options->flags & BlitOptions::ForceFallback)
                forceFallback = true;
            if (options->flags & BlitOptions::OverrideMask)
                maskPlane = options->mask;
        }

        if (!forceFallback) {
            if (alpha != CDSRasterBlit::FullOpacity) {
                if (!alpha)
                    return;
                if (maskPlane && CDSRasterBlit::maskOpacity[formatPair]) {
                    CDSRasterBlit::maskOpacity[formatPair](
                        &dst, &src, GetColorPlane(), source->GetColorPlane(), source->stride, stride, palette,
                        key, maskPlane, source->dimensions.x, alpha);
                    return;
                }
                if (CDSRasterBlit::opacity[formatPair]) {
                    CDSRasterBlit::opacity[formatPair](
                        &dst, &src, GetColorPlane(), source->GetColorPlane(), source->stride, stride, palette,
                        key, alpha);
                    return;
                }
            }
            if (maskPlane && CDSRasterBlit::mask[formatPair]) {
                CDSRasterBlit::mask[formatPair](
                    &dst, &src, GetColorPlane(), source->GetColorPlane(), source->stride, stride, palette,
                    key, maskPlane, source->dimensions.x);
                return;
            }
            if (key != NoColorKey && CDSRasterBlit::keyed[formatPair]) {
                CDSRasterBlit::keyed[formatPair](
                    &dst, &src, GetColorPlane(), source->GetColorPlane(), source->stride, stride, palette,
                    key);
                return;
            }
        }
    }

    if (CDSRasterBlit::opaque[formatPair] && !forceFallback) {
        CDSRasterBlit::opaque[formatPair](
            &dst, &src, GetColorPlane(), source->GetColorPlane(), source->stride, stride, palette,
            GetPaletteEntries());
    } else {
        BlitOpaqueFallback(dst, source, src);
    }
}

void CDSImage::Serialize(IDSStream* stream) {
    const bool hasMask = mask.get() != NULL;
    stream->WriteBytes(&dimensions, sizeof(dimensions));
    stream->WriteBytes(&format, sizeof(format));
    stream->WriteBytes(&stride, sizeof(stride));
    stream->WriteBytes(&colorKey, sizeof(colorKey));
    stream->WriteBytes(&opacity, sizeof(opacity));
    stream->WriteBytes(&colorCount, sizeof(colorCount));
    stream->WriteBytes(&hasMask, sizeof(hasMask));
    stream->WriteBytes(pixels.get(), ComputeBufferSize());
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
    colorCount = CDSRasterBlit::colorCounts[format];
    stride = desc.lPitch;
    colorKey = NoColorKey;
    opacity = UCHAR_MAX;
    ResetClip();

    pixels.reset(static_cast<uchar*>(desc.lpSurface));
}

void IDSImage::SetBlitMask(uchar* plane) {
    mask.reset(plane);
}

void IDSImage::NotifyDirtyRect(const RECT* areas, uint count) {
    for (int i = subscribers.size; i;)
        SubscriberAt(--i)->OnDirty(this, areas, count);
}

void IDSImage::NotifyMove(const Point* delta) {
    for (int i = subscribers.size; i;)
        SubscriberAt(--i)->OnMove(this, delta);
}

void IDSImage::NotifyRegionList(int count, const Region* regions) {
    for (int i = subscribers.size; i;)
        SubscriberAt(--i)->OnRegions(this, count, regions);
}

void IDSImage::BroadcastFrameMarker(ushort marker) {
    for (int i = subscribers.size; i;)
        SubscriberAt(--i)->OnFrameMarker(this, marker);
}

void IDSImage::Allocate(int width, int height, CDSRasterBlit::Format type, bool packed, int colors) {
    FreeBuffers();
    colorCount = colors == DefaultColorCount ? CDSRasterBlit::colorCounts[type] : colors;
    dimensions.Set(width, height);
    format = type;
    stride = PackedStride(width, type);
    if (!packed)
        stride = (stride + sizeof(DWORD) - 1) & ~(sizeof(DWORD) - 1);

    pixels.allocate(ComputeAllocationSize());
    colorKey = NoColorKey;
    opacity = UCHAR_MAX;
    ResetClip();
}

void IDSImage::AllocMaskPlane() {
    mask.allocate(GetMaskSize());
}

void IDSImage::CopyMaskPlane(uchar* source) {
    const uint bytes = GetMaskSize();
    mask.allocate(bytes);
    memcpy(mask.get(), source, bytes);
}

void IDSImage::NotifyDirtyAll() {
    CDSRect bounds(0, 0, dimensions.x, dimensions.y);
    NotifyDirtyRect(&bounds, 1);
}

void IDSImage::NotifySubscribersOnTrackSwitch(IDSImage* replacement) {
    CDynPtrArray snapshot;
    snapshot.Assign(subscribers);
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
    stream->ReadBytes(&colorCount, sizeof(colorCount));
    stream->ReadBytes(&hasMask, sizeof(hasMask));

    ResetClip();
    pixels.allocate(ComputeAllocationSize());
    stream->ReadBytes(pixels.get(), ComputeBufferSize());
    if (hasMask) {
        const uint bytes = GetMaskSize();
        mask.allocate(bytes);
        stream->ReadBytes(mask.get(), bytes);
    }
}
