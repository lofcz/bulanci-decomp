#include "CDSBitmapHeaders.h"
#include "CDSBmpImage.h"
#include "CDSRasterBlit.h"
#include "CDSHeapBuffer.h"
#include "CDSSimpleException.h"
#include "IDSStream.h"
#include <stddef.h>
#include <string.h>

C_ASSERT(offsetof(CDSColor, blue) == offsetof(RGBQUAD, rgbBlue));
C_ASSERT(offsetof(CDSColor, green) == offsetof(RGBQUAD, rgbGreen));
C_ASSERT(offsetof(CDSColor, red) == offsetof(RGBQUAD, rgbRed));

static const WORD BitmapSignature = MAKEWORD('B', 'M');

enum {
    GreenMask555 = 0x03e0,
    NonGreenMask555 = USHRT_MAX ^ GreenMask555,
    NonGreenMask565 = USHRT_MAX ^ CDSRasterBlit::GreenMask565,
    RedGreenMask555 = (CDSRasterBlit::RedMask565 >> 1) | GreenMask555
};

ClassRegEntry CDSBmpImage::classInfo(ClassId, &CDSObject::classInfo, CreateObject);

CDSInterfaceLink CDSBmpImage::imageLink(&classInfo, &IDSImage::interfaceInfo,
    CastClassInterface<CDSBmpImage, IDSImage>);

CDSInterfaceLink CDSBmpImage::referencedLink(&classInfo, &IDSReferenced::interfaceInfo,
    CastClassInterface<CDSBmpImage, IDSReferenced>);

CDSInterfaceLink CDSBmpImage::streamableLink(&classInfo, &IDSStreamable::interfaceInfo,
    CastClassInterface<CDSBmpImage, IDSStreamable>);

CDSInterfaceLink CDSBmpImage::resourceLink(&classInfo, &IDSResource::interfaceInfo,
    CastClassInterface<CDSBmpImage, IDSResource>);

CDSObject* CDSBmpImage::GetOwner() {
    return this;
}

void CDSBmpImage::ReleaseObject() {
    ReleaseRef();
}

void CDSBmpImage::Deserialize(IDSStream* stream) {
    const LONGLONG start = stream->TellPosition();
    BITMAPFILEHEADER file;
    stream->ReadValue(file);
    if (file.bfType != BitmapSignature)
        CDSSimpleException::Throw(CDSSimpleException::InvalidFormat, GameText::InvalidFileFormat);

    BITMAPINFO bitmap;
    BITMAPINFOHEADER& info = bitmap.bmiHeader;
    stream->ReadValue(info);
    if (info.biCompression != BI_RGB)
        CDSSimpleException::Throw(CDSSimpleException::InvalidFormat, GameText::InvalidFileFormat);

    const CDSRasterBlit::Format type = MapBitCountToFormat(info.biBitCount);
    int colors = info.biClrUsed;
    if (!colors)
        colors = CDSRasterBlit::colorCounts[type];
    Allocate(info.biWidth, info.biHeight, type, false, colors);
    stream->Seek(start + info.biSize + sizeof(file), IDSStream::SeekFromStart);
    if (info.biBitCount <= CDSRasterBlit::MaxIndexBits)
        stream->ReadBytes(GetPaletteEntries(), BitmapPaletteBytes(colors));

    int rows = dimensions.y;
    uchar* row = GetColorPlane() + stride * rows;
    while (rows--) {
        row -= stride;
        stream->ReadBytes(row, stride);
    }

    if (format == CDSRasterBlit::RGB565) {
        const int width = dimensions.x;
        rows = dimensions.y;
        row = GetColorPlane();
        while (rows--) {
#if defined(_MSC_VER) && defined(_M_IX86)
            __asm {
                mov esi, row
                mov ecx, width
            expand555:
                mov ax, [esi]
                mov bx, ax
                and bx, GreenMask555
                and ax, NonGreenMask555
                shl ah, 1
                shl bx, 1
                or ax, bx
                mov [esi], ax
                add esi, 2
                dec ecx
                jnz expand555
            }
#else
            ushort* pixel = reinterpret_cast<ushort*>(row);
            for (int x = 0; x < width; ++x) {
                const ushort color = *pixel;
                *pixel++ = static_cast<ushort>(((color & RedGreenMask555) << 1) |
                                               (color & CDSRasterBlit::BlueMask565));
            }
#endif
            row += stride;
        }
    }
}

CDSBmpImage::CDSBmpImage() {}

ClassRegEntry* CDSBmpImage::GetObjectClassTable() {
    return &classInfo;
}

CDSBmpImage::CDSBmpImage(const IDSImage::Point& size, CDSRasterBlit::Format type, bool packed)
    : IDSImage(size, type, packed) {}

void CDSBmpImage::Serialize(IDSStream* stream) {
    if (!ValidateStride(false)) {
        CDSBmpImage aligned(dimensions, format, false);
        if (HasPalette()) {
            const int count = colorCount;
            memcpy(aligned.GetPaletteEntries(), GetPaletteEntries(), BitmapPaletteBytes(count));
        }
#if !defined(_MSC_VER) || !defined(_M_IX86)
        memset(aligned.GetColorPlane(), 0, aligned.stride * dimensions.y);
#endif
        aligned.BlitDispatch(NULL, this, NULL, NULL);
        aligned.Serialize(stream);
        return;
    }
    if (format == CDSRasterBlit::BGRA32) {
        CDSBmpImage rgb(dimensions, CDSRasterBlit::BGR24, false);
#if !defined(_MSC_VER) || !defined(_M_IX86)
        memset(rgb.GetColorPlane(), 0, rgb.stride * dimensions.y);
#endif
        rgb.BlitDispatch(NULL, this, NULL, NULL);
        rgb.Serialize(stream);
        return;
    }

    BITMAPINFO bitmap;
    BITMAPINFOHEADER& info = bitmap.bmiHeader;
    FillBitmapInfoHeader(&info);
    int colors = 0;
    if (HasPalette())
        colors = colorCount;
    const uint dibSize = stride * dimensions.y + BitmapPaletteBytes(colors) + info.biSize;
    BITMAPFILEHEADER file;
    file.bfType = BitmapSignature;
    file.bfSize = sizeof(file) + dibSize;
    file.bfReserved1 = file.bfReserved2 = 0;
    file.bfOffBits = sizeof(file) + info.biSize + BitmapPaletteBytes(colors);
    stream->WriteValue(file);
    stream->WriteValue(info);
    if (HasPalette())
        stream->WriteBytes(GetPaletteEntries(), BitmapPaletteBytes(colors));

    int rows = dimensions.y;
    uchar* row = GetColorPlane() + stride * rows;
    CDSHeapBuffer rgb555Row;
    if (format == CDSRasterBlit::RGB565) {
        rgb555Row.allocate(stride);
#if !defined(_MSC_VER) || !defined(_M_IX86)
        memset(rgb555Row.get(), 0, stride);
#endif
    }
    uchar* output = rgb555Row.get();
    while (rows--) {
        row -= stride;
        if (format == CDSRasterBlit::RGB565) {
            const int width = dimensions.x;
#if defined(_MSC_VER) && defined(_M_IX86)
            __asm {
                mov esi, row
                mov edi, output
                mov ecx, width
            reduce565:
                mov ax, [esi]
                mov bx, ax
                and ax, NonGreenMask565
                shr ah, 1
                shr bx, 1
                and bx, GreenMask555
                or ax, bx
                mov [edi], ax
                add esi, 2
                add edi, 2
                dec ecx
                jnz reduce565
            }
#else
            const ushort* src = reinterpret_cast<const ushort*>(row);
            ushort* dst = reinterpret_cast<ushort*>(output);
            for (int x = 0; x < width; ++x) {
                const ushort color = *src++;
                *dst++ = static_cast<ushort>(((color >> 1) & RedGreenMask555) |
                                             (color & CDSRasterBlit::BlueMask565));
            }
#endif
        } else {
            output = row;
        }
        stream->WriteBytes(output, stride);
    }
}

void* __cdecl CDSBmpImage::CreateObject() {
    return new CDSBmpImage;
}
