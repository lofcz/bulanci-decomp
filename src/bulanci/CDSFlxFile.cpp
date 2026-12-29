#include "CDSFlxFile.h"
#include <string.h>

CDSObject* CDSFlxFile::GetOwner() {
    return this;
}

struct FlxHeader {
    uint totalSize, maxFrameSize, loopOffset;
    int colorKey;
    CDSImage::Point dimensions;
    CDSRasterBlit::Format format;
    uint durationMs, frameCount;
};
STATIC_ASSERT(sizeof(FlxHeader) == 0x24);

#pragma pack(push, 1)
struct FlxPoint {
    short x, y;
};

struct FlxRegion {
    uchar id;
    FlxPoint position;
};

struct FlxMarker {
    ushort id;
};

struct FlxChunk;

struct FlxFrame {
    uint size;
    uchar chunkCount;

    static FlxFrame* At(const CDSHeapBuffer& buffer, size_t offset = 0) {
        return reinterpret_cast<FlxFrame*>(buffer.get() + offset);
    }

    FlxChunk* FirstChunk() { return reinterpret_cast<FlxChunk*>(this + 1); }
};

struct FlxChunk {
    enum Type {
        RleColor = 0, DeltaColor = 4, CopyColor = 8, Palette = 9,
        Move = 10, Regions = 11, FrameMarker = 12, Opacity = 13, RleMask = 14, DeltaMask = 15
    };
    uint size;
    uchar type;

    template<class T>
    const T& Payload() const {
        return *reinterpret_cast<const T*>(this + 1);
    }

    uint DataSize() const { return size - sizeof(FlxChunk); }
    uchar* Data() { return reinterpret_cast<uchar*>(this + 1); }
    FlxChunk* Next() {
        return reinterpret_cast<FlxChunk*>(Data() + DataSize());
    }
};
#pragma pack(pop)
STATIC_ASSERT(sizeof(FlxFrame) == 5);
STATIC_ASSERT(sizeof(FlxChunk) == 5);
STATIC_ASSERT(sizeof(FlxPoint) == 4);
STATIC_ASSERT(sizeof(FlxRegion) == 5);
STATIC_ASSERT(sizeof(FlxMarker) == 2);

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

ClassRegEntry CDSFlxFile::classInfo(ClassId, &CDSObject::classInfo, CreateObject);

CDSInterfaceLink CDSFlxFile::videoSourceLink(&classInfo, &IDSVideoSource::interfaceInfo,
    CastClassInterface<CDSFlxFile, IDSVideoSource>);

CDSInterfaceLink CDSFlxFile::referencedLink(&classInfo, &IDSReferenced::interfaceInfo,
    CastClassInterface<CDSFlxFile, IDSReferenced>);

CDSInterfaceLink CDSFlxFile::streamableLink(&classInfo, &IDSStreamable::interfaceInfo,
    CastClassInterface<CDSFlxFile, IDSStreamable>);

CDSInterfaceLink CDSFlxFile::resourceLink(&classInfo, &IDSResource::interfaceInfo,
    CastClassInterface<CDSFlxFile, IDSResource>);

CDSClassRegistry* IDSVideoSource::GetInterfaceTypeInfo() {
    return &interfaceInfo;
}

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

void CDSFlxFile::DecodeCopyColor(size_t bytes, void* source, void* destination) {
    memcpy(destination, source, bytes);
}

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

void CDSFlxFile::ResetCursor(CursorHandle& cursor, IDSImage*) {
    cursor = 0;
}

void CDSFlxFile::DecodeRegionList(size_t bytes, const uchar* source, CDSImage::Raster* image) {
    const uchar* end = source + bytes;
    enum { MaxRegions = 32 };
    CDSImage::Region regions[MaxRegions];
    int count = 0;
    while (source < end && count < MaxRegions) {
        const FlxRegion* region = reinterpret_cast<const FlxRegion*>(source);
        regions[count].id = region->id;
        regions[count].position.x = region->position.x;
        regions[count].position.y = region->position.y;
        source += sizeof(FlxRegion);
        ++count;
    }
    if (count)
        image->NotifyRegionList(count, regions);
}

ClassRegEntry* CDSFlxFile::GetObjectClassTable() {
    return &classInfo;
}

void CDSFlxFile::ReleaseObject() {
    ReleaseRef();
}

void* CDSFlxFile::CreateObject() {
    return new CDSFlxFile;
}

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

void CDSFlxFile::CloseStream() {
    if (stream) {
        frameData.allocate(frameDataSize);
        stream->Seek(frameDataStart, IDSStream::SeekFromStart);
        stream->ReadBytes(frameData.get(), frameDataSize);
        stream.Clear();
    }
}

IDSImage* CDSFlxFile::CreateBoundClone() {
    IDSImage* image = new CDSImage(dimensions, format, true);
    image->colorKey = colorKey;
    return image;
}

void CDSFlxFile::DecodeFrame(CursorHandle& cursor, IDSImage* image) {
    FlxFrame* frame;
    if (stream) {
        stream->Seek(frameDataStart + cursor, IDSStream::SeekFromStart);
        uint size;
        stream->ReadBytes(&size, sizeof(size));
        if (!frameData.get())
            frameData.allocate(maxFrameSize);
        frame = FlxFrame::At(frameData);
        frame->size = size;
        stream->ReadBytes(&frame->chunkCount, size - sizeof(size));
    } else {
        frame = FlxFrame::At(frameData, cursor);
    }

    const CursorHandle frameOffset = cursor;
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
            DecodePaletteRgb(bytes, data, image->GetPaletteEntries());
            dirty = true;
            break;
        case FlxChunk::Move: {
            const FlxPoint& movement = chunk->Payload<FlxPoint>();
            delta.x = movement.x;
            delta.y = movement.y;
            image->NotifyMove(&delta);
            break;
        }
        case FlxChunk::Regions:
            DecodeRegionList(bytes, data, image);
            break;
        case FlxChunk::FrameMarker:
            image->BroadcastFrameMarker(chunk->Payload<FlxMarker>().id);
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

    if (frameOffset == cursor) {
        cursor += frame->size;
        if (cursor >= frameDataSize)
            cursor = loopOffset;
    }
}
