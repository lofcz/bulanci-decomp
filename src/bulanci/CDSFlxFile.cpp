#include "CDSFlxFile.h"

// !PROLOGUE BEGIN
#include <string.h>

CDSObject* CDSFlxFile::GetOwner() {
    return this;
}

struct FlxHeader {
    uint totalSize, frameSize, firstFrameOffset;
    int transparent;
    CDSImage::Point dimensions;
    int format;
    uint duration, lastFrame;
};
STATIC_ASSERT(sizeof(FlxHeader) == 0x24);

#pragma pack(push, 1)
struct FlxFrame {
    uint size;
    uchar count;
};

struct FlxChunk {
    enum Type {
        RleColor = 0, DeltaColor = 4, CopyColor = 8, Palette = 9,
        Move = 10, Regions = 11, FrameTime = 12, Opacity = 13, RleMask = 14, DeltaMask = 15
    };
    uint size;
    uchar type;
};
struct FlxMove {
    short x, y;
};
#pragma pack(pop)
STATIC_ASSERT(sizeof(FlxFrame) == 5);
STATIC_ASSERT(sizeof(FlxChunk) == 5);

static inline ushort ReadFlxWord(const uchar*& source) {
    ushort value = static_cast<ushort>(source[0] | (source[1] << 8));
    source += 2;
    return value;
}

// A negative length copies literals. Other lengths encode one less than
// the number of copies of the following value.
static inline void DecodeRun(int length, const uchar*& source, uchar*& dest) {
    if (length < 0) {
        memcpy(dest, source, -length);
        source -= length;
        dest -= length;
    } else {
        memset(dest, *source++, length + 1);
        dest += length + 1;
    }
}

static inline void AssignStream(CDSStreamRef& stream, IDSStream& source) {
    source.AddRef();
    stream.Reset(&source);
}
// !PROLOGUE END

// !FUNC 0x0047cdd0 BEGIN
/* 47CDD0-47CDF2 00022 */
ClassRegEntry flxFileClass(0x34, &DAT_004b7bfc, CDSFlxFile::CreateObject);
// !FUNC 0x0047cdd0 END

// !FUNC 0x0047e8b0 BEGIN
/* 47E8B0-47E8B1 00001 */
// Compiler-generated exit callback for flxFileClass.
// !FUNC 0x0047e8b0 END

// !FUNC 0x0047ce00 BEGIN
/* 47CE00-47CE25 00025 */
CDSInterfaceLink flxFileVideoSource(&flxFileClass, &DAT_004b836c,
    CastClassInterface<CDSFlxFile, IDSVideoSource>);
// !FUNC 0x0047ce00 END

// !FUNC 0x0047e8c0 BEGIN
/* 47E8C0-47E8C1 00001 */
// Compiler-generated exit callback for flxFileVideoSource.
// !FUNC 0x0047e8c0 END

// !FUNC 0x0047ce30 BEGIN
/* 47CE30-47CE55 00025 */
CDSInterfaceLink flxFileReferenced(&flxFileClass, &DAT_004b7c20,
    CastClassInterface<CDSFlxFile, IDSReferenced>);
// !FUNC 0x0047ce30 END

// !FUNC 0x0047e8d0 BEGIN
/* 47E8D0-47E8D1 00001 */
// Compiler-generated exit callback for flxFileReferenced.
// !FUNC 0x0047e8d0 END

// !FUNC 0x0047ce60 BEGIN
/* 47CE60-47CE85 00025 */
CDSInterfaceLink flxFileStreamable(&flxFileClass, &DAT_004b7cd8,
    CastClassInterface<CDSFlxFile, IDSStreamable>);
// !FUNC 0x0047ce60 END

// !FUNC 0x0047e8e0 BEGIN
/* 47E8E0-47E8E1 00001 */
// Compiler-generated exit callback for flxFileStreamable.
// !FUNC 0x0047e8e0 END

// !FUNC 0x0043c7b0 BEGIN
/* 43C7B0-43C7BF 0000F */
// CastClassInterface specialization for IDSStreamable.
// !FUNC 0x0043c7b0 END

// !FUNC 0x0047ce90 BEGIN
/* 47CE90-47CEB5 00025 */
CDSInterfaceLink flxFileResource(&flxFileClass, &DAT_004b7f04,
    CastClassInterface<CDSFlxFile, IDSResource>);
// !FUNC 0x0047ce90 END

// !FUNC 0x0047e8f0 BEGIN
/* 47E8F0-47E8F1 00001 */
// Compiler-generated exit callback for flxFileResource.
// !FUNC 0x0047e8f0 END

// !FUNC 0x00432730 BEGIN
/* 432730-43273F 0000F */
// CastClassInterface specialization for IDSResource.
// !FUNC 0x00432730 END

// !FUNC 0x00428da0 BEGIN
/* 428DA0-428DA6 00006 */
CDSClassRegistry* IDSVideoSource::GetInterfaceTypeInfo() {
    return &DAT_004b836c;
}
// !FUNC 0x00428da0 END

// !FUNC 0x00432740 BEGIN
/* 432740-432778 00038 */
void CDSFlxFile::DecodeRleColor(size_t bytes, const uchar* source, void* destination) {
#if defined(_MSC_VER) && defined(_M_IX86)
    // Each REP leaves ECX zero for the next byte or word count.
    __asm {
        mov esi, source
        mov edi, destination
        mov edx, esi
        add edx, bytes
        xor ecx, ecx

    readRun:
        mov cl, [esi]
        inc esi
        cmp cl, 0
        jl copyLiterals
        jg fillRun
        mov cx, [esi]
        add esi, 2
    fillRun:
        inc ecx
        lodsb
        rep stosb
        cmp esi, edx
        jne readRun
        jmp done

    copyLiterals:
        neg cl
        rep movsb
        cmp esi, edx
        jne readRun
    done:
    }
#else
    const uchar* end = source + bytes;
    uchar* dest = static_cast<uchar*>(destination);
    while (source < end) {
        int length = static_cast<signed char>(*source++);
        if (!length)
            length = ReadFlxWord(source);
        DecodeRun(length, source, dest);
    }
#endif
}
// !FUNC 0x00432740 END

// !FUNC 0x00432780 BEGIN
/* 432780-4327D5 00055 */
void CDSFlxFile::DecodeDeltaColor(size_t bytes, const uchar* source, void* destination) {
#if defined(_MSC_VER) && defined(_M_IX86)
    __asm {
        mov esi, source
        mov edi, destination
        mov edx, esi
        add edx, bytes
        xor ecx, ecx

    readSkip:
        xor eax, eax
        lodsb
        cmp al, 0ffh
        jne skipPixels
        lodsw
    skipPixels:
        add edi, eax
        mov cl, [esi]
        inc esi
        cmp cl, 0
        jg fillRun
        je readSkip
        cmp cl, 80h
        jne shortLiterals

        // The extended count is signed. Zero fills one pixel.
        mov cx, [esi]
        add esi, 2
        cmp cx, 0
        jl longLiterals
        jg fillRun
    fillRun:
        inc ecx
        lodsb
        rep stosb
        cmp esi, edx
        jne readSkip
        jmp done

    longLiterals:
        neg cx
        jmp copyLiterals
    shortLiterals:
        neg cl
    copyLiterals:
        rep movsb
        cmp esi, edx
        jne readSkip
    done:
    }
#else
    const uchar* end = source + bytes;
    uchar* dest = static_cast<uchar*>(destination);
    while (source < end) {
        uint skip = *source++;
        if (skip == 0xff)
            skip = ReadFlxWord(source);
        dest += skip;
        int length = static_cast<signed char>(*source++);
        if (!length)
            continue;
        if (length == -128)
            length = static_cast<short>(ReadFlxWord(source));
        DecodeRun(length, source, dest);
    }
#endif
}
// !FUNC 0x00432780 END

// !FUNC 0x004327e0 BEGIN
/* 4327E0-4327F8 00018 */
void CDSFlxFile::DecodeCopyColor(size_t bytes, void* source, void* destination) {
    memcpy(destination, source, bytes);
}
// !FUNC 0x004327e0 END

// !FUNC 0x00432800 BEGIN
/* 432800-432839 00039 */
void CDSFlxFile::DecodePaletteRgb(size_t bytes, const uchar* source, void* destination) {
#if defined(_MSC_VER) && defined(_M_IX86)
    // Each packed BGR triple leaves the fourth palette byte untouched.
    __asm {
        mov esi, source
        mov edi, destination
        mov edx, esi
        add edx, bytes

    readRange:
        xor eax, eax
        lodsb
        shl eax, 2
        add edi, eax
        xor eax, eax
        lodsb
        inc eax
    copyEntry:
        mov cx, [esi]
        mov [edi], cx
        mov cl, [esi + 2]
        mov [edi + 2], cl
        add esi, 3
        add edi, 4
        dec eax
        jne copyEntry
        cmp esi, edx
        jne readRange
    }
#else
    const uchar* end = source + bytes;
    CDSColor* palette = static_cast<CDSColor*>(destination);
    while (source < end) {
        palette += *source++;
        int count = *source++ + 1;
        while (count--) {
            palette->blue = *source++;
            palette->green = *source++;
            palette->red = *source++;
            ++palette;
        }
    }
#endif
}
// !FUNC 0x00432800 END

// !FUNC 0x00432840 BEGIN
/* 432840-43284D 0000D */
void CDSFlxFile::ResetCursor(uint* cursor, IDSImage*) {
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
ClassRegEntry* CDSFlxFile::GetObjectClassTable() {
    return &flxFileClass;
}
// !FUNC 0x004328e0 END

// !FUNC 0x004328f0 BEGIN
/* 4328F0-4328F8 00008 */
// Generated by VC8 for the IDSReferenced destructor adjustment.
// !FUNC 0x004328f0 END

// !FUNC 0x00432900 BEGIN
/* 432900-432908 00008 */
// Generated by VC8 for the IDSStreamable owner adjustment.
// !FUNC 0x00432900 END

// !FUNC 0x00432910 BEGIN
/* 432910-432918 00008 */
// Generated by VC8 for the IDSVideoSource destructor adjustment.
// !FUNC 0x00432910 END

// !FUNC 0x00432920 BEGIN
/* 432920-432928 00008 */
// Generated by VC8 for the IDSStreamable destructor adjustment.
// !FUNC 0x00432920 END

// !FUNC 0x00432930 BEGIN
/* 432930-432938 00008 */
// Generated by VC8 for the IDSResource owner adjustment.
// !FUNC 0x00432930 END

// !FUNC 0x00432940 BEGIN
/* 432940-432948 00008 */
// Generated by VC8 for the IDSResource destructor adjustment.
// !FUNC 0x00432940 END

// !FUNC 0x00432950 BEGIN
/* 432950-432979 00029 */
void CDSFlxFile::ReleaseObject() {
    ReleaseRef();
}
// !FUNC 0x00432950 END

// !FUNC 0x00432980 BEGIN
/* 432980-432988 00008 */
// Generated by VC8 for the IDSReferenced release adjustment.
// !FUNC 0x00432980 END

// !FUNC 0x00432990 BEGIN
/* 432990-432998 00008 */
// Generated by VC8 for the IDSVideoSource release adjustment.
// !FUNC 0x00432990 END

// !FUNC 0x004329a0 BEGIN
/* 4329A0-4329A8 00008 */
// Generated by VC8 for the IDSStreamable release adjustment.
// !FUNC 0x004329a0 END

// !FUNC 0x004329b0 BEGIN
/* 4329B0-4329B8 00008 */
// Generated by VC8 for the IDSResource release adjustment.
// !FUNC 0x004329b0 END

// !FUNC 0x004329c0 BEGIN
/* 4329C0-432A43 00083 */
// Generated by VC8 for the implicit virtual destructor.
// !FUNC 0x004329c0 END

// !FUNC 0x00432a50 BEGIN
/* 432A50-432A9C 0004C */
void* CDSFlxFile::CreateObject() {
    return new CDSFlxFile;
}
// !FUNC 0x00432a50 END

// !FUNC 0x00432aa0 BEGIN
/* 432AA0-432ABE 0001E */
// Generated by VC8 for the scalar deleting destructor.
// !FUNC 0x00432aa0 END

// !FUNC 0x00432ac0 BEGIN
/* 432AC0-432B5D 0009D */
void CDSFlxFile::Deserialize(IDSStream* source) {
    AssignStream(stream, *source);

    FlxHeader header;
    stream->ReadBytes(&header, sizeof(header));
    bodyPosition = stream->TellPosition();
    dimensions.x = header.dimensions.x;
    dimensions.y = header.dimensions.y;
    format = header.format;
    SetTiming(header.duration, header.lastFrame);
    dataSize = header.totalSize - sizeof(header);
    firstFrameOffset = header.firstFrameOffset;
    frameSize = header.frameSize;
    transparent = header.transparent;
}
// !FUNC 0x00432ac0 END

// !FUNC 0x00432b60 BEGIN
/* 432B60-432BD2 00072 */
void CDSFlxFile::CloseStream() {
    if (stream) {
        buffer.allocate(dataSize);
        stream->Seek(bodyPosition, 0);
        stream->ReadBytes(buffer.get(), dataSize);
        stream.Clear();
    }
}
// !FUNC 0x00432b60 END

// !FUNC 0x00432be0 BEGIN
/* 432BE0-432C51 00071 */
IDSImage* CDSFlxFile::CreateBoundClone() {
    IDSImage* image = new CDSImage(dimensions, format, 1);
    image->transparent = transparent;
    return image;
}
// !FUNC 0x00432be0 END

// !FUNC 0x00432c60 BEGIN
/* 432C60-432E94 00234, including the 16-entry switch table */
void CDSFlxFile::DecodeFrame(uint* cursor, IDSImage* image) {
    FlxFrame* frame;
    if (stream) {
        stream->Seek(bodyPosition + *cursor, IDSStream::SeekFromStart);
        uint size;
        stream->ReadBytes(&size, sizeof(size));
        if (!buffer.get())
            buffer.allocate(frameSize);
        frame = reinterpret_cast<FlxFrame*>(buffer.get());
        frame->size = size;
        stream->ReadBytes(&frame->count, size - sizeof(size));
    } else {
        frame = reinterpret_cast<FlxFrame*>(buffer.get() + *cursor);
    }

    uint position = *cursor;
    bool dirty = false;
    IDSImage::Point delta;
    uchar count = frame->count;
    FlxChunk* chunk = reinterpret_cast<FlxChunk*>(frame + 1);
    while (count--) {
        uchar* data = reinterpret_cast<uchar*>(chunk + 1);
        uint bytes = chunk->size - sizeof(FlxChunk);
        switch (chunk->type) {
        case FlxChunk::RleColor:
            DecodeRleColor(bytes, data, image->GetColorPlane());
            dirty = true;
            break;
        case FlxChunk::DeltaColor:
            DecodeDeltaColor(bytes, data, image->GetColorPlane());
            dirty = true;
            break;
        case FlxChunk::CopyColor:
            DecodeCopyColor(bytes, data, image->GetColorPlane());
            dirty = true;
            break;
        case FlxChunk::Palette:
            DecodePaletteRgb(bytes, data, image->GetPaletteBuffer());
            dirty = true;
            break;
        case FlxChunk::Move: {
            const FlxMove* movement = reinterpret_cast<const FlxMove*>(data);
            delta.x = movement->x;
            delta.y = movement->y;
            image->NotifyMove(&delta);
            break;
        }
        case FlxChunk::Regions:
            DecodeRegionList(bytes, data, image);
            break;
        case FlxChunk::FrameTime:
            image->BroadcastFrameTimeHint(*reinterpret_cast<const ushort*>(data));
            break;
        case FlxChunk::Opacity:
            image->opacity = *data;
            dirty = true;
            break;
        case FlxChunk::RleMask:
            if (!image->mask.get())
                image->AllocMaskPlane();
            DecodeRleColor(bytes, data, image->mask.get());
            dirty = true;
            break;
        case FlxChunk::DeltaMask:
            DecodeDeltaColor(bytes, data, image->mask.get());
            dirty = true;
            break;
        }
        chunk = reinterpret_cast<FlxChunk*>(reinterpret_cast<uchar*>(chunk) + chunk->size);
    }
    if (dirty)
        image->NotifyDirtyAll();

    // A region or timing callback can seek during dispatch.
    if (position == *cursor) {
        *cursor += frame->size;
        if (*cursor >= dataSize)
            *cursor = firstFrameOffset;
    }
}
// !FUNC 0x00432c60 END

