#include "CDSBmpImage.h"
#include "CDSHeapBuffer.h"
#include "CDSBitmapHeaders.h"
#include "CDSSimpleException.h"
#include "IDSStream.h"
#include <string.h>

static const WORD BitmapSignature = 'B' | ('M' << 8);

ClassRegEntry bmpImageClass(CDSBmpImage::ClassId, &objectClass, CDSBmpImage::CreateObject);

CDSInterfaceLink bmpImageInterface(&bmpImageClass, &imageInterfaceType,
    CastClassInterface<CDSBmpImage, IDSImage>);

CDSInterfaceLink bmpImageReferenced(&bmpImageClass, &referencedInterface,
    CastClassInterface<CDSBmpImage, IDSReferenced>);

CDSInterfaceLink bmpImageStreamable(&bmpImageClass, &streamableInterface,
    CastClassInterface<CDSBmpImage, IDSStreamable>);

CDSInterfaceLink bmpImageResource(&bmpImageClass, &resourceInterface,
    CastClassInterface<CDSBmpImage, IDSResource>);

CDSObject* CDSBmpImage::GetOwner() {
    return this;
}

void CDSBmpImage::ReleaseObject() {
    ReleaseRef();
}

void CDSBmpImage::Deserialize(IDSStream* stream) {
    const longlong start = stream->TellPosition();
    BITMAPFILEHEADER file;
    stream->ReadBytes(&file, sizeof(file));
    if (file.bfType != BitmapSignature)
        CDSSimpleException::CDSSimpleException_Throw(
            CDSSimpleException::InvalidFormat, GameText::InvalidFileFormat);

    BITMAPINFO bitmap;
    BITMAPINFOHEADER& info = bitmap.bmiHeader;
    stream->ReadBytes(&info, sizeof(info));
    if (info.biCompression != BI_RGB)
        CDSSimpleException::CDSSimpleException_Throw(
            CDSSimpleException::InvalidFormat, GameText::InvalidFileFormat);

    const int type = MapBitCountToFormat(info.biBitCount);
    int colors = info.biClrUsed;
    if (!colors)
        colors = imageColorCounts[type];
    CDSImage_Allocate(info.biWidth, info.biHeight, type, false, colors);
    stream->Seek(start + info.biSize + sizeof(file), IDSStream::SeekFromStart);
    if (info.biBitCount <= 8)
        stream->ReadBytes(GetPaletteBuffer(), colors * sizeof(RGBQUAD));

    int rows = dimensions.y;
    uchar* row = static_cast<uchar*>(GetColorPlane()) + stride * rows;
    while (rows--) {
        row -= stride;
        stream->ReadBytes(row, stride);
    }

    if (format == CDSRasterBlit::RGB565) {
        const int width = dimensions.x;
        rows = dimensions.y;
        row = static_cast<uchar*>(GetColorPlane());
        while (rows--) {
#if defined(_MSC_VER) && defined(_M_IX86)
            __asm {
                mov esi, row
                mov ecx, width
            expand555:
                mov ax, [esi]
                mov bx, ax
                and bx, 03e0h
                and ax, 0fc1fh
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
                *pixel++ = static_cast<ushort>(((color & 0x7fe0) << 1) | (color & 0x1f));
            }
#endif
            row += stride;
        }
    }
}

CDSBmpImage::CDSBmpImage() {}

ClassRegEntry* CDSBmpImage::GetObjectClassTable() {
    return &bmpImageClass;
}

CDSBmpImage::CDSBmpImage(const IDSImage::Point& size, int type, char packed)
    : IDSImage(size, type, packed) {
}

void CDSBmpImage::Serialize(IDSStream* stream) {
    if (!CDSBmpImage_ValidateStride(false)) {
        CDSBmpImage aligned(dimensions, format, false);
        if (HasPalette()) {
            const int count = paletteEntries;
            memcpy(aligned.GetPaletteBuffer(), GetPaletteBuffer(),
                   count * sizeof(RGBQUAD));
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
    CDSBmpImage_FillBitmapInfoHeader(&info);
    int colors = 0;
    if (HasPalette())
        colors = paletteEntries;
    const uint dibSize = stride * dimensions.y + colors * sizeof(RGBQUAD) + info.biSize;
    BITMAPFILEHEADER file;
    file.bfType = BitmapSignature;
    file.bfSize = sizeof(file) + dibSize;
    file.bfReserved1 = file.bfReserved2 = 0;
    file.bfOffBits = sizeof(file) + info.biSize + colors * sizeof(RGBQUAD);
    stream->WriteBytes(&file, sizeof(file));
    stream->WriteBytes(&info, sizeof(info));
    if (HasPalette())
        stream->WriteBytes(GetPaletteBuffer(), colors * sizeof(RGBQUAD));

    int rows = dimensions.y;
    uchar* row = static_cast<uchar*>(GetColorPlane()) + stride * rows;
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
                and ax, 0f81fh
                shr ah, 1
                shr bx, 1
                and bx, 03e0h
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
                *dst++ = static_cast<ushort>(((color & 0xffc0) >> 1) | (color & 0x1f));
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
