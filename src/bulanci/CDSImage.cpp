#include "CDSImage.h"

// !PROLOGUE BEGIN
#include "_Globals.h"
#include "IDSStream.h"
#include "Runtime.h"
#include <stddef.h>

extern const void* const imageVtable_00483784[];
extern const void* const rasterVtable_00483770[];
extern const void* const referencedVtable_0048375c[];
extern const void* const streamVtable_00483740[];
extern const void* const resourceVtable_00483728[];
extern const uint bitsPerPixel_004b0050[];

struct tagBITMAPINFOHEADER {
    DWORD biSize;
    long biWidth, biHeight;
    WORD biPlanes, biBitCount;
    DWORD biCompression, biSizeImage;
    long biXPelsPerMeter, biYPelsPerMeter;
    DWORD biClrUsed, biClrImportant;
};
STATIC_ASSERT(sizeof(BITMAPINFOHEADER) == 40);

static inline void FreePlane(uchar*& plane) {
    if (plane)
        reinterpret_cast<_Globals*>(&DAT_004b7c94)->Runtime_Free(plane);
    plane = 0;
}

static inline void AllocatePlane(uchar*& plane, size_t size) {
    FreePlane(plane);
    _Globals* allocator = reinterpret_cast<_Globals*>(&DAT_004b7c94);
    plane = static_cast<uchar*>(allocator->Runtime_MallocOrThrow(size));
}

// !PROLOGUE END

// !FUNC 0x00425580 BEGIN
/* 425580-4255D9 00059 */
CDSImage* CDSImage::CDSImage_InitDefaults() throw() {
    raster.width = 0;
    raster.height = 0;
    raster.pixels = 0;
    raster.mask = 0;
    raster.bounds[0] = 0;
    raster.bounds[1] = 0;
    raster.bounds[2] = 0;
    raster.bounds[3] = 0;
    raster.subscribers.entries = 0;
    raster.subscribers.count = 0;
    raster.subscribers.size = 0;
    raster.subscribers.growth = 8;
    refs = 1;
    chain = 0;
    vtable = imageVtable_00483784;
    raster.vtable = rasterVtable_00483770;
    referencedVtable = referencedVtable_0048375c;
    streamHost.vtable = streamVtable_00483740;
    resourceVtable = resourceVtable_00483728;
    return this;
}
// !FUNC 0x00425580 END

// !FUNC 0x004255e0 BEGIN
/* 4255E0-4255E6 00006 */
uchar* CDSImage::CDSImage_GetTypeInfo() {
    return reinterpret_cast<uchar*>(&DAT_004b8268);
}
// !FUNC 0x004255e0 END

// !FUNC 0x004255f0 BEGIN
/* 4255F0-4255F6 00006 */
uchar* CDSImage::CDSImage_GetTypeInfo_IDSReferenced() {
    return reinterpret_cast<uchar*>(&DAT_004b8270);
}
// !FUNC 0x004255f0 END

// !FUNC 0x00425600 BEGIN
/* 425600-425608 00008 */
uchar CDSImage::CDSImage_AdjustThisOffset(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00425600 END

// !FUNC 0x00425610 BEGIN
/* 425610-425618 00008 */
uchar CDSImage::CDSFont_ScalarDeletingDtor_thunk_Sub4_CDSImage(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00425610 END

// !FUNC 0x00431d90 BEGIN
/* 431D90-431D98 00008 */
uchar CDSImage::CDSChain_AdjustThisOffset_ThisMinus48(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00431d90 END

// !FUNC 0x00431dc0 BEGIN
/* 431DC0-431DC8 00008 */
uchar CDSImage::CDSImage_ReleaseRefcount_thunk_Sub4(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00431dc0 END

// !FUNC 0x00431dd0 BEGIN
/* 431DD0-431DD8 00008 */
uchar CDSImage::CDSImage_ReleaseRefThunk(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00431dd0 END

// !FUNC 0x004322d0 BEGIN
/* 4322D0-4322D8 00008 */
uchar CDSImage::CDSChain_AdjustThisOffset_ThisMinus54(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x004322d0 END

// !FUNC 0x004322f0 BEGIN
/* 4322F0-432319 00029 */
void CDSImage::CDSImage_ReleaseRefcount() {
    reinterpret_cast<IDSReferenced*>(&referencedVtable)->ReleaseRef();
}
// !FUNC 0x004322f0 END

// !FUNC 0x00432320 BEGIN
/* 432320-432328 00008 */
uchar CDSImage::CDSImage_ReleaseRefcount_thunk_Sub58(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00432320 END





// !FUNC 0x00437520 BEGIN
/* 437520-437528 00008 */
uchar CDSImage::CDSImage_ScalarDeletingDtorThunk(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00437520 END

// !FUNC 0x00437530 BEGIN
/* 437530-437538 00008 */
uchar CDSImage::CDSImage_ScalarDeletingDtor_thunk_Sub58(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00437530 END

// !FUNC 0x00437540 BEGIN
/* 437540-437548 00008 */
uchar CDSImage::CDSFont_ScalarDeletingDtor_thunk_Sub4c(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00437540 END

// !FUNC 0x00437550 BEGIN
/* 437550-437558 00008 */
uchar CDSImage::CDSImage_ReleaseRefcount_thunk_Sub4c(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00437550 END

// !FUNC 0x004375c0 BEGIN
/* 4375C0-4375DE 0001E */
void* CDSImage::CDSImage_ScalarDeletingDtor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x004375c0 END

// !FUNC 0x00435fe0 BEGIN
/* 435FE0-43601F 0003F */
int CDSImage::Raster::ComputeBufferSize(char omitPalette) {
    if (paletteEntries && format <= 3)
        return stride * height + (omitPalette ? 0 : paletteEntries * 4);
    return stride * height;
}
// !FUNC 0x00435fe0 END


// !FUNC 0x00425460 BEGIN
/* 425460-4254EE 0008E */
void* CDSImage::CDSImage_ctor(int* param_1, int param_2, char param_3) { STUB_BODY(); return 0; }
// !FUNC 0x00425460 END

// !FUNC 0x004254f0 BEGIN
/* 4254F0-42557D 0008D */
void CDSImage::CDSImage_dtor(void* param_1) { STUB_BODY(); }
// !FUNC 0x004254f0 END

// !FUNC 0x00436020 BEGIN
/* 436020-436055 00035 */
bool CDSImage::Raster::CDSBmpImage_ValidateStride(char packed) {
    if (packed)
        return (bitsPerPixel_004b0050[format] * width + 7) / 8 == stride;
    return (stride & 3) == 0;
}
// !FUNC 0x00436020 END

// !FUNC 0x00436060 BEGIN
/* 436060-4360CA 0006A */
void CDSImage::Raster::CDSBmpImage_FillBitmapInfoHeader(BITMAPINFOHEADER* out) {
    int colors = 0;
    if (paletteEntries > 0 && paletteEntries <= 256)
        colors = paletteEntries;
    out->biSize = sizeof(*out);
    out->biBitCount = static_cast<WORD>(bitsPerPixel_004b0050[format]);
    out->biClrImportant = 0;
    out->biClrUsed = paletteEntries == colors ? 0 : colors;
    out->biCompression = 0;
    out->biHeight = height;
    out->biWidth = width;
    out->biPlanes = 1;
    out->biSizeImage = stride * height;
    out->biXPelsPerMeter = 0;
    out->biYPelsPerMeter = 0;
}
// !FUNC 0x00436060 END

// !FUNC 0x004360d0 BEGIN
/* 4360D0-4360E9 00019 */
void* CDSImage::Raster::GetPaletteBuffer() {
    if (pixels && paletteEntries > 0 && paletteEntries <= 256)
        return pixels;
    return 0;
}
// !FUNC 0x004360d0 END

// !FUNC 0x004360f0 BEGIN
/* 4360F0-43610B 0001B */
void* CDSImage::Raster::GetColorPlane() {
    if (!pixels)
        return 0;
    if (paletteEntries > 0 && paletteEntries <= 256)
        return pixels + paletteEntries * 4;
    return pixels;
}
// !FUNC 0x004360f0 END

// !FUNC 0x00436110 BEGIN
/* 436110-436125 00015 */
uint* CDSImage::Raster::GetPaletteEntry(uint* out, int index) {
    *out = static_cast<uint*>(GetPaletteBuffer())[index];
    return out;
}
// !FUNC 0x00436110 END

// !FUNC 0x004362f0 BEGIN
/* 4362F0-43630E 0001E */
uint CDSImage::Raster::ComputeAllocationSize() {
    return (ComputeBufferSize(0) + 11u) / 12 * 12;
}
// !FUNC 0x004362f0 END

// !FUNC 0x00436750 BEGIN
/* 436750-436759 00009 */
void CDSImage::Raster::ClearBufferPointers() {
    pixels = 0;
    mask = 0;
}
// !FUNC 0x00436750 END

// !FUNC 0x00436760 BEGIN
/* 436760-436768 00008 */
void CDSImage::Raster::ClearMaskPointer() {
    mask = 0;
}
// !FUNC 0x00436760 END

// !FUNC 0x004368d0 BEGIN
/* 4368D0-436C60 00390 */
void CDSImage::Raster::BlitDispatch(const RECT* destination, Raster* source, const RECT* sourceBounds, const uint* options) { STUB_BODY(); }
// !FUNC 0x004368d0 END

// !FUNC 0x00436c60 BEGIN
/* 436C60-436D1E 000BE */
void CDSImage::StreamHost::CDSImage_Save(IDSStream* stream) {
    CDSImage* image = reinterpret_cast<CDSImage*>(reinterpret_cast<uchar*>(this) - offsetof(CDSImage, streamHost));
    bool hasMask = image->raster.mask != 0;
    stream->WriteBytes(&image->raster.width, sizeof(image->raster.width) + sizeof(image->raster.height));
    stream->WriteBytes(&image->raster.format, sizeof(image->raster.format));
    stream->WriteBytes(&image->raster.stride, sizeof(image->raster.stride));
    stream->WriteBytes(&image->raster.transparent, sizeof(image->raster.transparent));
    stream->WriteBytes(&image->raster.opacity, sizeof(image->raster.opacity));
    stream->WriteBytes(&image->raster.paletteEntries, sizeof(image->raster.paletteEntries));
    stream->WriteBytes(&hasMask, sizeof(hasMask));
    Raster& raster = image->raster;
    stream->WriteBytes(image->raster.pixels, raster.ComputeBufferSize(0));
    if (hasMask)
        stream->WriteBytes(image->raster.mask, raster.height * raster.width);
}
// !FUNC 0x00436c60 END

// !FUNC 0x00436d50 BEGIN
/* 436D50-436D87 00037 */
void CDSImage::Raster::FreeBuffers() {
    FreePlane(pixels);
    FreePlane(mask);
}
// !FUNC 0x00436d50 END

// !FUNC 0x00436e40 BEGIN
/* 436E40-436E73 00033 */
void CDSImage::Raster::NotifyDirtyRect(const RECT* area, uint flags) {
    for (int i = subscribers.size; i; )
        SubscriberAt(--i)->OnDirty(this, area, flags);
}
// !FUNC 0x00436e40 END

// !FUNC 0x00436e80 BEGIN
/* 436E80-436EAD 0002D */
void CDSImage::Raster::NotifyMove(const Point* delta) {
    for (int i = subscribers.size; i; )
        SubscriberAt(--i)->OnMove(this, delta);
}
// !FUNC 0x00436e80 END

// !FUNC 0x00436eb0 BEGIN
/* 436EB0-436EE4 00034 */
void CDSImage::Raster::NotifyRegionList(int length, const Region* regions) {
    for (int i = subscribers.size; i; )
        SubscriberAt(--i)->OnRegions(this, length, regions);
}
// !FUNC 0x00436eb0 END

// !FUNC 0x00436ef0 BEGIN
/* 436EF0-436F1D 0002D */
void CDSImage::Raster::BroadcastFrameTimeHint(uint time) {
    for (int i = subscribers.size; i; )
        SubscriberAt(--i)->OnFrameTime(this, time);
}
// !FUNC 0x00436ef0 END

// !FUNC 0x00436f40 BEGIN
/* 436F40-436FEE 000AE */
void CDSImage::Raster::CDSImage_Allocate(int w, int h, int type, char packed, int colors) { STUB_BODY(); }
// !FUNC 0x00436f40 END

// !FUNC 0x00436ff0 BEGIN
/* 436FF0-437025 00035 */
void CDSImage::Raster::AllocMaskPlane() {
    AllocatePlane(mask, height * width);
}
// !FUNC 0x00436ff0 END

// !FUNC 0x00437030 BEGIN
/* 437030-437079 00049 */
void CDSImage::Raster::CopyMaskPlane(uchar* source) {
    uint bytes = height * width;
    AllocatePlane(mask, bytes);
    Runtime::MSVCRT::_memcpy(mask, source, bytes);
}
// !FUNC 0x00437030 END

// !FUNC 0x00437080 BEGIN
/* 437080-4370AA 0002A */
void CDSImage::Raster::NotifyDirtyAll() {
    RECT rect;
    rect.left = 0;
    rect.top = 0;
    rect.right = width;
    rect.bottom = height;
    NotifyDirtyRect(&rect, 1);
}
// !FUNC 0x00437080 END

// !FUNC 0x004370b0 BEGIN
/* 4370B0-437152 000A2 */
void CDSImage::Raster::NotifySubscribersOnTrackSwitch(void* track) { STUB_BODY(); }
// !FUNC 0x004370b0 END

// !FUNC 0x00437160 BEGIN
/* 437160-437285 00125 */
void CDSImage::StreamHost::CDSImage_Load(IDSStream* stream) { STUB_BODY(); }
// !FUNC 0x00437160 END

