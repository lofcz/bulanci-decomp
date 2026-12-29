#include "CDSBmpImage.h"
#include "CDSAllocator.h"
#include "_Globals.h"
#include "CDSBitmapHeaders.h"
#include "CDSRasterBlit.h"
#include "CDSSimpleException.h"
#include "IDSStream.h"
#include <string.h>

inline CDSBmpImage::RowScratch::~RowScratch() {
    if (data)
        DAT_004b7c94.Free(data);
}

// !FUNC 0x0047cce0 BEGIN
/* 47CCE0-47CD02 00022 */
ClassRegEntry bmpImageClass(0x16, &DAT_004b7bfc, CDSBmpImage::CreateObject);
// !FUNC 0x0047cce0 END

// !FUNC 0x0047e860 BEGIN
/* 47E860-47E861 00001 */
// Compiler-generated exit callback for bmpImageClass.
// !FUNC 0x0047e860 END

// !FUNC 0x0047cd10 BEGIN
/* 47CD10-47CD35 00025 */
CDSInterfaceLink bmpImageInterface(&bmpImageClass, &DAT_004b8268,
    CastClassInterface<CDSBmpImage, IDSImage>);
// !FUNC 0x0047cd10 END

// !FUNC 0x0047e870 BEGIN
/* 47E870-47E871 00001 */
// Compiler-generated exit callback for bmpImageInterface.
// !FUNC 0x0047e870 END

// !FUNC 0x0047cd40 BEGIN
/* 47CD40-47CD65 00025 */
CDSInterfaceLink bmpImageReferenced(&bmpImageClass, &DAT_004b7c20,
    CastClassInterface<CDSBmpImage, IDSReferenced>);
// !FUNC 0x0047cd40 END

// !FUNC 0x0047e880 BEGIN
/* 47E880-47E881 00001 */
// Compiler-generated exit callback for bmpImageReferenced.
// !FUNC 0x0047e880 END

// !FUNC 0x004320b0 BEGIN
/* 4320B0-4320BF 0000F */
// CastClassInterface specialization for IDSReferenced.
// !FUNC 0x004320b0 END

// !FUNC 0x0047cd70 BEGIN
/* 47CD70-47CD95 00025 */
CDSInterfaceLink bmpImageStreamable(&bmpImageClass, &DAT_004b7cd8,
    CastClassInterface<CDSBmpImage, IDSStreamable>);
// !FUNC 0x0047cd70 END

// !FUNC 0x0047e890 BEGIN
/* 47E890-47E891 00001 */
// Compiler-generated exit callback for bmpImageStreamable.
// !FUNC 0x0047e890 END

// !FUNC 0x00435c10 BEGIN
/* 435C10-435C1F 0000F */
// CastClassInterface specialization for IDSStreamable.
// !FUNC 0x00435c10 END

// !FUNC 0x0047cda0 BEGIN
/* 47CDA0-47CDC5 00025 */
CDSInterfaceLink bmpImageResource(&bmpImageClass, &DAT_004b7f04,
    CastClassInterface<CDSBmpImage, IDSResource>);
// !FUNC 0x0047cda0 END

// !FUNC 0x0047e8a0 BEGIN
/* 47E8A0-47E8A1 00001 */
// Compiler-generated exit callback for bmpImageResource.
// !FUNC 0x0047e8a0 END

// !FUNC 0x00431430 BEGIN
/* 431430-43143F 0000F */
// CastClassInterface specialization for IDSResource.
// !FUNC 0x00431430 END

CDSObject* CDSBmpImage::GetOwner() {
    return reinterpret_cast<CDSObject*>(this);
}

void CDSBmpImage::ReleaseObject() {
    ReleaseRef();
}

// !FUNC 0x00425130 BEGIN
/* 425130-42515F 0002F */
void CDSBmpImage::RowScratch::Allocate(size_t size) {
    if (data)
        DAT_004b7c94.Free(data);
    data = 0;
    data = static_cast<uchar*>(DAT_004b7c94.Allocate(size));
}
// !FUNC 0x00425130 END

// !FUNC 0x004320c0 BEGIN
/* 4320C0-432230 00170 */
void CDSBmpImage::Deserialize(IDSStream* stream) {
    longlong start = stream->TellPosition();
    BITMAPFILEHEADER file;
    stream->ReadBytes(&file, sizeof(file));
    if (file.bfType != 0x4d42)
        CDSSimpleException::CDSSimpleException_Throw(9, 11);

    BITMAPINFOHEADER info;
    stream->ReadBytes(&info, sizeof(info));
    if (info.biCompression)
        CDSSimpleException::CDSSimpleException_Throw(9, 11);

    const int type = MapBitCountToFormat(info.biBitCount);
    int colors = info.biClrUsed;
    if (!colors)
        colors = DAT_004b0030[type];
    CDSImage_Allocate(info.biWidth, info.biHeight, type, 0, colors);
    stream->Seek(start + info.biSize + sizeof(file), IDSStream::SeekFromStart);
    if (info.biBitCount <= 8)
        stream->ReadBytes(GetPaletteBuffer(), colors * sizeof(CDSColor));

    int rows = dimensions.y;
    uchar* row = static_cast<uchar*>(GetColorPlane()) + stride * rows;
    while (rows--) {
        row -= stride;
        stream->ReadBytes(row, stride);
    }

    // Expand the 5-bit green channel to the internal RGB565 layout.
    if (format == CDSRasterBlit::RGB565) {
        int width = dimensions.x;
        rows = dimensions.y;
        row = static_cast<uchar*>(GetColorPlane());
        while (rows--) {
            ushort* pixel = reinterpret_cast<ushort*>(row);
            for (int x = 0; x < width; ++x) {
                ushort color = *pixel;
                *pixel++ = static_cast<ushort>(((color & 0x7fe0) << 1) | (color & 0x1f));
            }
            row += stride;
        }
    }
}
// !FUNC 0x004320c0 END

// !FUNC 0x00432230 BEGIN
/* 432230-432289 00059 */
CDSBmpImage::CDSBmpImage() {}
// !FUNC 0x00432230 END

// !FUNC 0x00432290 BEGIN
/* 432290-432296 00006 */
ClassRegEntry* CDSBmpImage::GetObjectClassTable() {
    return &bmpImageClass;
}
// !FUNC 0x00432290 END

// !FUNC 0x004322a0 BEGIN
// VC8 generates the IDSReferenced deleting destructor adjustment.
// !FUNC 0x004322a0 END

// !FUNC 0x004322b0 BEGIN
// VC8 generates the IDSStreamable deleting destructor adjustment.
// !FUNC 0x004322b0 END

// !FUNC 0x004322c0 BEGIN
// VC8 generates the IDSResource deleting destructor adjustment.
// !FUNC 0x004322c0 END

// !FUNC 0x004322e0 BEGIN
// VC8 generates the IDSImage deleting destructor adjustment.
// !FUNC 0x004322e0 END

// !FUNC 0x00432330 BEGIN
/* 432330-4323C5 00095 */
CDSBmpImage::CDSBmpImage(const IDSImage::Point& size, int type, char packed)
    : IDSImage(size, type, packed) {
}
// !FUNC 0x00432330 END

// !FUNC 0x004323d0 BEGIN
// The implicit destructor detaches the resource and destroys the image.
// !FUNC 0x004323d0 END

// !FUNC 0x00432440 BEGIN
/* 432440-4326D7 00297 */
void CDSBmpImage::Serialize(IDSStream* stream) {
    if (!CDSBmpImage_ValidateStride(0)) {
        CDSBmpImage aligned(dimensions, format, 0);
        if (HasPalette())
            memcpy(aligned.GetPaletteBuffer(), GetPaletteBuffer(),
                   paletteEntries * sizeof(CDSColor));
        memset(aligned.GetColorPlane(), 0, aligned.stride * dimensions.y);
        aligned.BlitDispatch(0, this, 0, 0);
        aligned.Serialize(stream);
        return;
    }
    if (format == CDSRasterBlit::BGRA32) {
        CDSBmpImage rgb(dimensions, CDSRasterBlit::BGR24, 0);
        memset(rgb.GetColorPlane(), 0, rgb.stride * dimensions.y);
        rgb.BlitDispatch(0, this, 0, 0);
        rgb.Serialize(stream);
        return;
    }

    BITMAPINFOHEADER info;
    CDSBmpImage_FillBitmapInfoHeader(&info);
    int colors = 0;
    if (HasPalette())
        colors = paletteEntries;
    uint paletteSize = colors * sizeof(CDSColor);
    BITMAPFILEHEADER file;
    file.bfType = 0x4d42;
    file.bfSize = sizeof(file) + info.biSize + paletteSize + stride * dimensions.y;
    file.bfReserved1 = file.bfReserved2 = 0;
    file.bfOffBits = sizeof(file) + info.biSize + paletteSize;
    stream->WriteBytes(&file, sizeof(file));
    stream->WriteBytes(&info, sizeof(info));
    if (HasPalette())
        stream->WriteBytes(GetPaletteBuffer(), paletteSize);

    int rows = dimensions.y;
    int pitch = stride;
    uchar* row = static_cast<uchar*>(GetColorPlane()) + pitch * rows;
    RowScratch scratch;
    if (format == CDSRasterBlit::RGB565) {
        scratch.Allocate(pitch);
        // An odd-width 16-bit scanline ends with two alignment bytes.
        memset(scratch.data, 0, pitch);
    }
    uchar* output = scratch.data;
    while (rows--) {
        row -= stride;
        if (format == CDSRasterBlit::RGB565) {
            // BI_RGB stores 16-bit pixels as RGB555.
            const ushort* src = reinterpret_cast<const ushort*>(row);
            ushort* dst = reinterpret_cast<ushort*>(output);
            for (int x = 0; x < dimensions.x; ++x) {
                ushort color = *src++;
                *dst++ = static_cast<ushort>(((color & 0xffc0) >> 1) | (color & 0x1f));
            }
        } else {
            output = row;
        }
        stream->WriteBytes(output, stride);
    }
}
// !FUNC 0x00432440 END

// !FUNC 0x004326e0 BEGIN
/* 4326E0-4326F8 00018 */
void* __cdecl CDSBmpImage::CreateObject() {
    return new CDSBmpImage;
}
// !FUNC 0x004326e0 END

// !FUNC 0x00432700 BEGIN
// VC8 generates the primary deleting destructor.
// !FUNC 0x00432700 END
