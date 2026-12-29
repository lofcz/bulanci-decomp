#include "CDSBmpImage.h"
#include "CDSHeapBuffer.h"
#include "CDSBitmapHeaders.h"
#include "CDSSimpleException.h"
#include "IDSStream.h"
#include <string.h>

static const WORD BitmapSignature = 'B' | ('M' << 8);

// !FUNC 0x0047cce0 BEGIN
ClassRegEntry bmpImageClass(CDSBmpImage::ClassId, &objectClass, CDSBmpImage::CreateObject);
// !FUNC 0x0047cce0 END

// !FUNC 0x0047e860 BEGIN
// !FUNC 0x0047e860 END

// !FUNC 0x0047cd10 BEGIN
CDSInterfaceLink bmpImageInterface(&bmpImageClass, &imageInterfaceType,
    CastClassInterface<CDSBmpImage, IDSImage>);
// !FUNC 0x0047cd10 END

// !FUNC 0x0047e870 BEGIN
// !FUNC 0x0047e870 END

// !FUNC 0x0047cd40 BEGIN
CDSInterfaceLink bmpImageReferenced(&bmpImageClass, &referencedInterface,
    CastClassInterface<CDSBmpImage, IDSReferenced>);
// !FUNC 0x0047cd40 END

// !FUNC 0x0047e880 BEGIN
// !FUNC 0x0047e880 END

// !FUNC 0x004320b0 BEGIN
// !FUNC 0x004320b0 END

// !FUNC 0x0047cd70 BEGIN
CDSInterfaceLink bmpImageStreamable(&bmpImageClass, &streamableInterface,
    CastClassInterface<CDSBmpImage, IDSStreamable>);
// !FUNC 0x0047cd70 END

// !FUNC 0x0047e890 BEGIN
// !FUNC 0x0047e890 END

// !FUNC 0x00435c10 BEGIN
// !FUNC 0x00435c10 END

// !FUNC 0x0047cda0 BEGIN
CDSInterfaceLink bmpImageResource(&bmpImageClass, &resourceInterface,
    CastClassInterface<CDSBmpImage, IDSResource>);
// !FUNC 0x0047cda0 END

// !FUNC 0x0047e8a0 BEGIN
// !FUNC 0x0047e8a0 END

// !FUNC 0x00431430 BEGIN
// !FUNC 0x00431430 END

CDSObject* CDSBmpImage::GetOwner() {
    return this;
}

void CDSBmpImage::ReleaseObject() {
    ReleaseRef();
}

// !FUNC 0x00425130 BEGIN
// !FUNC 0x00425130 END

// !FUNC 0x004320c0 BEGIN
/* 4320C0-432230 00170 */
void CDSBmpImage::Deserialize(IDSStream* stream) {
    const longlong start = stream->TellPosition();
    BITMAPFILEHEADER file;
    stream->ReadBytes(&file, sizeof(file));
    if (file.bfType != BitmapSignature)
        CDSSimpleException::CDSSimpleException_Throw(
            CDSSimpleException::InvalidFormat, CDSSimpleException::BadFileFormat);

    BITMAPINFO bitmap;
    BITMAPINFOHEADER& info = bitmap.bmiHeader;
    stream->ReadBytes(&info, sizeof(info));
    if (info.biCompression != BI_RGB)
        CDSSimpleException::CDSSimpleException_Throw(
            CDSSimpleException::InvalidFormat, CDSSimpleException::BadFileFormat);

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
// !FUNC 0x004320c0 END

// !FUNC 0x00432230 BEGIN
CDSBmpImage::CDSBmpImage() {}
// !FUNC 0x00432230 END

// !FUNC 0x00432290 BEGIN
ClassRegEntry* CDSBmpImage::GetObjectClassTable() {
    return &bmpImageClass;
}
// !FUNC 0x00432290 END

// !FUNC 0x004322a0 BEGIN
// !FUNC 0x004322a0 END

// !FUNC 0x004322b0 BEGIN
// !FUNC 0x004322b0 END

// !FUNC 0x004322c0 BEGIN
// !FUNC 0x004322c0 END

// !FUNC 0x004322e0 BEGIN
// !FUNC 0x004322e0 END

// !FUNC 0x00432330 BEGIN
CDSBmpImage::CDSBmpImage(const IDSImage::Point& size, int type, char packed)
    : IDSImage(size, type, packed) {
}
// !FUNC 0x00432330 END

// !FUNC 0x004323d0 BEGIN
// !FUNC 0x004323d0 END

// !FUNC 0x00432440 BEGIN
/* 432440-4326D7 00297 */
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
// !FUNC 0x00432440 END

// !FUNC 0x004326e0 BEGIN
void* __cdecl CDSBmpImage::CreateObject() {
    return new CDSBmpImage;
}
// !FUNC 0x004326e0 END

// !FUNC 0x00432700 BEGIN
// !FUNC 0x00432700 END
