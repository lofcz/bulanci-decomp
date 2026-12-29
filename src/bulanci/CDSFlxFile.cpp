#include "CDSFlxFile.h"

// !PROLOGUE BEGIN
#include "Runtime.h"
#include "_Globals.h"
#include "IDSStream.h"
#include <stddef.h>

extern const void* const flxVtable_004872d0[];
extern const void* const sequenceVtable_004872a4[];
extern const void* const flxReferencedVtable_00487290[];
extern const void* const flxStreamVtable_00487274[];
extern const void* const flxResourceVtable_0048725c[];

CDSFlxFile::CDSFlxFile() {
    sequence.width = 0;
    sequence.height = 0;
    refs = 1;
    chain = 0;
    vtable = flxVtable_004872d0;
    sequence.vtable = sequenceVtable_004872a4;
    referencedVtable = flxReferencedVtable_00487290;
    streamHost.vtable = flxStreamVtable_00487274;
    resourceVtable = flxResourceVtable_0048725c;
    stream = 0;
    data = 0;
}

struct FlxHeader {
    uint totalSize, frameSize, firstFrameOffset;
    int transparent;
    CDSImage::Point dimensions;
    int format;
    uint duration, lastFrame;
};
STATIC_ASSERT(sizeof(FlxHeader) == 0x24);

static inline void AssignStream(IDSStream*& stream, IDSStream& source) {
    _Globals::CDSObject_AddRef(&source);
    if (stream)
        stream->Release();
    stream = &source;
}

static inline void AllocateFrameData(uchar*& data, size_t size) {
    _Globals* allocator = reinterpret_cast<_Globals*>(&DAT_004b7c94);
    if (data)
        allocator->Runtime_Free(data);
    data = 0;
    data = static_cast<uchar*>(allocator->Runtime_MallocOrThrow(size));
}
// !PROLOGUE END

// !FUNC 0x00432740 BEGIN
/* 432740-432778 00038 */
uchar CDSFlxFile::DecodeRleColor(int param_1, ushort* param_2, uchar* param_3) { STUB_BODY(); return 0; }
// !FUNC 0x00432740 END

// !FUNC 0x00432780 BEGIN
/* 432780-4327D5 00055 */
uchar CDSFlxFile::DecodeDeltaColor(int param_1, ushort* param_2, uchar* param_3) { STUB_BODY(); return 0; }
// !FUNC 0x00432780 END

// !FUNC 0x004327e0 BEGIN
/* 4327E0-4327F8 00018 */
void CDSFlxFile::DecodeCopyColor(size_t bytes, void* source, void* destination) {
    Runtime::MSVCRT::_memcpy(destination, source, bytes);
}
// !FUNC 0x004327e0 END

// !FUNC 0x00432800 BEGIN
/* 432800-432839 00039 */
uchar CDSFlxFile::DecodePaletteRgb(int param_1, uchar* param_2, ushort* param_3) { STUB_BODY(); return 0; }
// !FUNC 0x00432800 END

// !FUNC 0x00432840 BEGIN
/* 432840-43284D 0000D */
void CDSFlxFile::ResetCursor(uint* cursor, uint) {
    *cursor = 0;
}
// !FUNC 0x00432840 END

// !FUNC 0x00432850 BEGIN
/* 432850-4328D3 00083 */
void CDSFlxFile::DecodeRegionList(size_t bytes, const uchar* source, CDSImage::Raster* image) {
    const uchar* end = source + bytes;
    CDSImage::Region regions[32];
    int count = 0;
    while (source < end && count < 32) {
        regions[count].id = source[0];
        regions[count].position.x = *reinterpret_cast<const short*>(source + 1);
        regions[count].position.y = *reinterpret_cast<const short*>(source + 3);
        source += 5;
        ++count;
    }
    if (count)
        image->NotifyRegionList(count, regions);
}
// !FUNC 0x00432850 END

// !FUNC 0x004328e0 BEGIN
/* 4328E0-4328E6 00006 */
uchar* CDSFlxFile::GetClassRegistry() {
    return reinterpret_cast<uchar*>(&DAT_004b7e08);
}
// !FUNC 0x004328e0 END

// !FUNC 0x004328f0 BEGIN
/* 4328F0-4328F8 00008 */
uchar CDSFlxFile::CDSFlxFile_Sub1cDtor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x004328f0 END

// !FUNC 0x00432900 BEGIN
/* 432900-432908 00008 */
uchar CDSFlxFile::CDSFlxFile_Sub20ChainOp(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00432900 END

// !FUNC 0x00432910 BEGIN
/* 432910-432918 00008 */
uchar CDSFlxFile::CDSFlxFile_Sub04Dtor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00432910 END

// !FUNC 0x00432920 BEGIN
/* 432920-432928 00008 */
uchar CDSFlxFile::CDSFlxFile_Sub24Dtor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00432920 END

// !FUNC 0x00432930 BEGIN
/* 432930-432938 00008 */
uchar CDSFlxFile::CDSFlxFile_Sub24ChainOp(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00432930 END

// !FUNC 0x00432940 BEGIN
/* 432940-432948 00008 */
uchar CDSFlxFile::CDSFlxFile_Sub28Dtor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00432940 END

// !FUNC 0x00432950 BEGIN
/* 432950-432979 00029 */
void CDSFlxFile::ReleaseRef() {
    reinterpret_cast<IDSReferenced*>(&referencedVtable)->ReleaseRef();
}
// !FUNC 0x00432950 END

// !FUNC 0x00432980 BEGIN
/* 432980-432988 00008 */
uchar CDSFlxFile::CDSFlxFile_Sub1cRelease(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00432980 END

// !FUNC 0x00432990 BEGIN
/* 432990-432998 00008 */
uchar CDSFlxFile::CDSFlxFile_Sub04Release(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00432990 END

// !FUNC 0x004329a0 BEGIN
/* 4329A0-4329A8 00008 */
uchar CDSFlxFile::CDSFlxFile_Sub24Release(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x004329a0 END

// !FUNC 0x004329b0 BEGIN
/* 4329B0-4329B8 00008 */
uchar CDSFlxFile::CDSFlxFile_Sub28Release(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x004329b0 END

// !FUNC 0x004329c0 BEGIN
/* 4329C0-432A43 00083 */
uchar CDSFlxFile::DestructInPlace(uint* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x004329c0 END

// !FUNC 0x00432a50 BEGIN
/* 432A50-432A9C 0004C */
CDSFlxFile* CDSFlxFile::CreateObject() {
    return new CDSFlxFile;
}
// !FUNC 0x00432a50 END

// !FUNC 0x00432aa0 BEGIN
/* 432AA0-432ABE 0001E */
void* CDSFlxFile::ScalarDeletingDtor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00432aa0 END

// !FUNC 0x00432ac0 BEGIN
/* 432AC0-432B5D 0009D */
void CDSFlxFile::StreamHost::BindStream(IDSStream* source) {
    CDSFlxFile* file = reinterpret_cast<CDSFlxFile*>(reinterpret_cast<uchar*>(this) - offsetof(CDSFlxFile, streamHost));
    AssignStream(file->stream, *source);

    FlxHeader header;
    file->stream->ReadBytes(&header, sizeof(header));
    file->bodyPosition = file->stream->TellPosition();
    file->sequence.width = header.dimensions.x;
    file->sequence.height = header.dimensions.y;
    file->sequence.format = header.format;
    file->sequence.SetTiming(header.duration, header.lastFrame);
    file->dataSize = header.totalSize - sizeof(header);
    file->firstFrameOffset = header.firstFrameOffset;
    file->frameSize = header.frameSize;
    file->transparent = header.transparent;
}
// !FUNC 0x00432ac0 END

// !FUNC 0x00432b60 BEGIN
/* 432B60-432BD2 00072 */
void CDSFlxFile::Sequence::CloseStream() {
    CDSFlxFile* file = reinterpret_cast<CDSFlxFile*>(reinterpret_cast<uchar*>(this) - offsetof(CDSFlxFile, sequence));
    if (file->stream) {
        AllocateFrameData(file->data, file->dataSize);
        file->stream->Seek(file->bodyPosition, 0);
        file->stream->ReadBytes(file->data, file->dataSize);
        if (file->stream)
            file->stream->Release();
        file->stream = 0;
    }
}
// !FUNC 0x00432b60 END

// !FUNC 0x00432be0 BEGIN
/* 432BE0-432C51 00071 */
uchar CDSFlxFile::CreateBoundClone(void* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00432be0 END

// !FUNC 0x00432c60 BEGIN
/* 432C60-432E51 001F1 */
void CDSFlxFile::DecodeFrame(uint* param_1, uchar param_2) { STUB_BODY(); }
// !FUNC 0x00432c60 END

