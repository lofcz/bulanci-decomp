#include "CDSFlxFile.h"

// !PROLOGUE BEGIN
#include <string.h>

CDSObject* CDSFlxFile::GetOwner() {
    return this;
}

struct FlxHeader {
    uint totalSize, maxFrameSize, loopOffset;
    int colorKey;
    CDSImage::Point dimensions;
    int format;
    uint durationMs, frameCount;
};
STATIC_ASSERT(sizeof(FlxHeader) == 0x24);

#pragma pack(push, 1)
struct FlxChunk;

struct FlxFrame {
    uint size;
    uchar chunkCount;

    FlxChunk* FirstChunk() { return reinterpret_cast<FlxChunk*>(this + 1); }
};

struct FlxChunk {
    enum Type {
        RleColor = 0, DeltaColor = 4, CopyColor = 8, Palette = 9,
        Move = 10, Regions = 11, FrameTime = 12, Opacity = 13, RleMask = 14, DeltaMask = 15
    };
    uint size;
    uchar type;

    uint DataSize() const { return size - sizeof(FlxChunk); }
    uchar* Data() { return reinterpret_cast<uchar*>(this + 1); }
    FlxChunk* Next() {
        return reinterpret_cast<FlxChunk*>(reinterpret_cast<uchar*>(this) + size);
    }
};

struct FlxMove {
    short x, y;
};

struct FlxRegion {
    uchar id;
    short x, y;
};
#pragma pack(pop)
STATIC_ASSERT(sizeof(FlxFrame) == 5);
STATIC_ASSERT(sizeof(FlxChunk) == 5);
STATIC_ASSERT(sizeof(FlxMove) == 4);
STATIC_ASSERT(sizeof(FlxRegion) == 5);

static inline ushort ReadFlxWord(const uchar*& source) {
    const ushort value = static_cast<ushort>(source[0] | (source[1] << 8));
    source += sizeof(value);
    return value;
}

static inline void DecodeRun(int length, const uchar*& source, uchar*& dest) {
    if (length < 0) {
        const int literals = -length;
        memcpy(dest, source, literals);
        source += literals;
        dest += literals;
    } else {
        const int copies = length + 1;
        memset(dest, *source++, copies);
        dest += copies;
    }
}

// !PROLOGUE END

// !FUNC 0x0047cdd0 BEGIN
ClassRegEntry flxFileClass(CDSFlxFile::ClassId, &objectClass, CDSFlxFile::CreateObject);
// !FUNC 0x0047cdd0 END

// !FUNC 0x0047e8b0 BEGIN
// !FUNC 0x0047e8b0 END

// !FUNC 0x0047ce00 BEGIN
CDSInterfaceLink flxFileVideoSource(&flxFileClass, &videoSourceInterface,
    CastClassInterface<CDSFlxFile, IDSVideoSource>);
// !FUNC 0x0047ce00 END

// !FUNC 0x0047e8c0 BEGIN
// !FUNC 0x0047e8c0 END

// !FUNC 0x0047ce30 BEGIN
CDSInterfaceLink flxFileReferenced(&flxFileClass, &referencedInterface,
    CastClassInterface<CDSFlxFile, IDSReferenced>);
// !FUNC 0x0047ce30 END

// !FUNC 0x0047e8d0 BEGIN
// !FUNC 0x0047e8d0 END

// !FUNC 0x0047ce60 BEGIN
CDSInterfaceLink flxFileStreamable(&flxFileClass, &streamableInterface,
    CastClassInterface<CDSFlxFile, IDSStreamable>);
// !FUNC 0x0047ce60 END

// !FUNC 0x0047e8e0 BEGIN
// !FUNC 0x0047e8e0 END

// !FUNC 0x0043c7b0 BEGIN
// !FUNC 0x0043c7b0 END

// !FUNC 0x0047ce90 BEGIN
CDSInterfaceLink flxFileResource(&flxFileClass, &resourceInterface,
    CastClassInterface<CDSFlxFile, IDSResource>);
// !FUNC 0x0047ce90 END

// !FUNC 0x0047e8f0 BEGIN
// !FUNC 0x0047e8f0 END

// !FUNC 0x00432730 BEGIN
// !FUNC 0x00432730 END

// !FUNC 0x00428da0 BEGIN
CDSClassRegistry* IDSVideoSource::GetInterfaceTypeInfo() {
    return &videoSourceInterface;
}
// !FUNC 0x00428da0 END

// !FUNC 0x00432740 BEGIN
/* 432740-432778 00038 */
void CDSFlxFile::DecodeRleColor(size_t bytes, const uchar* source, void* destination) {
#if defined(_MSC_VER) && defined(_M_IX86)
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
    enum { ExtendedSkip = 0xff, ExtendedLength = -128 };
    const uchar* end = source + bytes;
    uchar* dest = static_cast<uchar*>(destination);
    while (source < end) {
        uint skip = *source++;
        if (skip == ExtendedSkip)
            skip = ReadFlxWord(source);
        dest += skip;
        int length = static_cast<signed char>(*source++);
        if (!length)
            continue;
        if (length == ExtendedLength)
            length = static_cast<short>(ReadFlxWord(source));
        DecodeRun(length, source, dest);
    }
#endif
}
// !FUNC 0x00432780 END

// !FUNC 0x004327e0 BEGIN
void CDSFlxFile::DecodeCopyColor(size_t bytes, void* source, void* destination) {
    memcpy(destination, source, bytes);
}
// !FUNC 0x004327e0 END

// !FUNC 0x00432800 BEGIN
/* 432800-432839 00039 */
void CDSFlxFile::DecodePaletteRgb(size_t bytes, const uchar* source, void* destination) {
#if defined(_MSC_VER) && defined(_M_IX86)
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
void CDSFlxFile::ResetCursor(uint* cursor, IDSImage*) {
    *cursor = 0;
}
// !FUNC 0x00432840 END

// !FUNC 0x00432850 BEGIN
void CDSFlxFile::DecodeRegionList(size_t bytes, const uchar* source, CDSImage::Raster* image) {
    const uchar* end = source + bytes;
    enum { MaxRegions = 32 };
    CDSImage::Region regions[MaxRegions];
    int count = 0;
    while (source < end && count < MaxRegions) {
        const FlxRegion* region = reinterpret_cast<const FlxRegion*>(source);
        regions[count].id = region->id;
        regions[count].position.x = region->x;
        regions[count].position.y = region->y;
        source += sizeof(FlxRegion);
        ++count;
    }
    if (count)
        image->NotifyRegionList(count, regions);
}
// !FUNC 0x00432850 END

// !FUNC 0x004328e0 BEGIN
ClassRegEntry* CDSFlxFile::GetObjectClassTable() {
    return &flxFileClass;
}
// !FUNC 0x004328e0 END

// !FUNC 0x004328f0 BEGIN
// !FUNC 0x004328f0 END

// !FUNC 0x00432900 BEGIN
// !FUNC 0x00432900 END

// !FUNC 0x00432910 BEGIN
// !FUNC 0x00432910 END

// !FUNC 0x00432920 BEGIN
// !FUNC 0x00432920 END

// !FUNC 0x00432930 BEGIN
// !FUNC 0x00432930 END

// !FUNC 0x00432940 BEGIN
// !FUNC 0x00432940 END

// !FUNC 0x00432950 BEGIN
void CDSFlxFile::ReleaseObject() {
    ReleaseRef();
}
// !FUNC 0x00432950 END

// !FUNC 0x00432980 BEGIN
// !FUNC 0x00432980 END

// !FUNC 0x00432990 BEGIN
// !FUNC 0x00432990 END

// !FUNC 0x004329a0 BEGIN
// !FUNC 0x004329a0 END

// !FUNC 0x004329b0 BEGIN
// !FUNC 0x004329b0 END

// !FUNC 0x004329c0 BEGIN
// !FUNC 0x004329c0 END

// !FUNC 0x00432a50 BEGIN
void* CDSFlxFile::CreateObject() {
    return new CDSFlxFile;
}
// !FUNC 0x00432a50 END

// !FUNC 0x00432aa0 BEGIN
// !FUNC 0x00432aa0 END

// !FUNC 0x00432ac0 BEGIN
void CDSFlxFile::Deserialize(IDSStream* source) {
    source->AddRef();
    stream.Reset(source);

    FlxHeader header;
    stream->ReadBytes(&header, sizeof(header));
    frameDataStart = stream->TellPosition();
    dimensions.x = header.dimensions.x;
    dimensions.y = header.dimensions.y;
    format = header.format;
    SetTiming(header.durationMs, header.frameCount);
    frameDataSize = header.totalSize - sizeof(header);
    loopOffset = header.loopOffset;
    maxFrameSize = header.maxFrameSize;
    colorKey = header.colorKey;
}
// !FUNC 0x00432ac0 END

// !FUNC 0x00432b60 BEGIN
void CDSFlxFile::CloseStream() {
    if (stream) {
        frameData.allocate(frameDataSize);
        stream->Seek(frameDataStart, IDSStream::SeekFromStart);
        stream->ReadBytes(frameData.get(), frameDataSize);
        stream.Clear();
    }
}
// !FUNC 0x00432b60 END

// !FUNC 0x00432be0 BEGIN
IDSImage* CDSFlxFile::CreateBoundClone() {
    IDSImage* image = new CDSImage(dimensions, format, true);
    image->colorKey = colorKey;
    return image;
}
// !FUNC 0x00432be0 END

// !FUNC 0x00432c60 BEGIN
void CDSFlxFile::DecodeFrame(uint* cursor, IDSImage* image) {
    FlxFrame* frame;
    if (stream) {
        stream->Seek(frameDataStart + *cursor, IDSStream::SeekFromStart);
        uint size;
        stream->ReadBytes(&size, sizeof(size));
        if (!frameData.get())
            frameData.allocate(maxFrameSize);
        frame = reinterpret_cast<FlxFrame*>(frameData.get());
        frame->size = size;
        stream->ReadBytes(&frame->chunkCount, size - sizeof(size));
    } else {
        frame = reinterpret_cast<FlxFrame*>(frameData.get() + *cursor);
    }

    const uint frameOffset = *cursor;
    bool dirty = false;
    IDSImage::Point delta;
    uchar chunksLeft = frame->chunkCount;
    FlxChunk* chunk = frame->FirstChunk();
    while (chunksLeft--) {
        uchar* data = chunk->Data();
        const uint bytes = chunk->DataSize();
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
        chunk = chunk->Next();
    }
    if (dirty)
        image->NotifyDirtyAll();

    if (frameOffset == *cursor) {
        *cursor += frame->size;
        if (*cursor >= frameDataSize)
            *cursor = loopOffset;
    }
}
// !FUNC 0x00432c60 END

