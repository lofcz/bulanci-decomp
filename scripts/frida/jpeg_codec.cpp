// Isolated x86 JPEG test adapter. Both codecs use the same stream contract.
#include "CDSJpegImage.h"
#include "CDSRasterBlit.h"
#include "CDSAllocator.h"
#include "CDSMemoryException.h"
#include "CDSSimpleException.h"
#include "IDSStream.h"
#include "Runtime.h"
#include <string.h>

extern "C" {
    void* DAT_004b84f8;
    int DAT_004b0030[CDSRasterBlit::FormatCount];
    uint DAT_004b0050[CDSRasterBlit::FormatCount];
}

namespace CDSRasterBlit {
    Opaque* opaque[TableSize];
    Keyed* keyed[TableSize];
    Opacity* opacity[TableSize];
    Mask* mask[TableSize];
    MaskOpacity* maskOpacity[TableSize];
}

namespace {
    uchar* imageBase;

    template<class T>
    T Original(uint address) {
        return reinterpret_cast<T>(imageBase + (address - 0x400000));
    }

    template<class T, int N>
    void Bind(T (&table)[N], uint address) {
        memcpy(table, Original<const void*>(address), sizeof(table));
    }

    void BindGame(uchar* base) {
        if (imageBase == base)
            return;
        imageBase = base;
        DAT_004b84f8 = *Original<void**>(0x4b84f8);
        Bind(DAT_004b0030, 0x4b0030);
        Bind(DAT_004b0050, 0x4b0050);
        Bind(CDSRasterBlit::opaque, 0x4b08c8);
        Bind(CDSRasterBlit::keyed, 0x4b09c8);
        Bind(CDSRasterBlit::opacity, 0x4b0ac8);
        Bind(CDSRasterBlit::mask, 0x4b0bc8);
        Bind(CDSRasterBlit::maskOpacity, 0x4b0cc8);
    }

    struct Stream : IDSStream {
        uchar* bytes;
        uint size, position, reads, writes;
        Stream(uchar* buffer, uint length) : bytes(buffer), size(length), position(0), reads(0), writes(0) {}
        CDSObject* GetOwner() { return 0; }
        void ReleaseObject() {}
        void ReadBytes(void* buffer, uint count) {
            if (!count || count > CDSJpegImage::BufferSize || count > size - position) throw 1;
            memcpy(buffer, bytes + position, count);
            position += count;
            ++reads;
        }
        void WriteBytes(const void* buffer, uint count) {
            if (!count || count > CDSJpegImage::BufferSize || count > size - position) throw 2;
            memcpy(bytes + position, buffer, count);
            position += count;
            ++writes;
        }
        void Flush() {}
        longlong GetSize() { return size; }
        longlong TellPosition() { return position; }
        void SetSize(longlong) { throw 3; }
        void Seek(longlong offset, int origin) {
            if (origin != SeekFromStart || offset < 0 || offset > size)
                throw 4;
            position = static_cast<uint>(offset);
        }
        void LockRegion(longlong, longlong) { throw 5; }
        void UnlockRegion(longlong, longlong) { throw 6; }
        CDsString GetStreamName() { throw 7; }
        void Close() {}
    };

    // The PE and the DLL have separate allocators. Release the PE output
    // through its owner before the empty, local CDSImage leaves scope.
    struct GameImage : CDSImage {
        ~GameImage() {
            typedef void (__thiscall *FreeBuffers)(IDSImage*);
            Original<FreeBuffers>(0x436d50)(this);
        }
    };

    bool EqualPixels(const IDSImage& a, const IDSImage& b) {
        if (a.dimensions != b.dimensions || a.format != b.format || a.stride != b.stride ||
                b.format != CDSRasterBlit::BGR24)
            return false;
        for (int y = 0; y < a.dimensions.y; ++y)
            if (memcmp(a.pixels.data + y * a.stride, b.pixels.data + y * b.stride, a.dimensions.x * 3))
                return false;
        return true;
    }

    struct Stats {
        uint count, encodedBytes, reads, writes, maxReads, maxWrites;
    };

    // Compare the byte stream and then decode it with both implementations.
    int RoundTrip(IDSImage* source, int quality, CDSJpegImage* object, uchar* a, uchar* b,
                  uint capacity, Stats* stats) {
        typedef void (__cdecl *Encode)(IDSStream*, IDSImage*, int);
        typedef void (__cdecl *Decode)(IDSStream*, int, IDSImage*);
        Stream game(a, capacity), test(b, capacity);
        Original<Encode>(0x431e50)(&game, source, quality);
        if (object)
            object->Serialize(&test);
        else
            CDSJpegImage::CompressFromImage(&test, source, quality);
        const uint buffers = (test.position + CDSJpegImage::BufferSize - 1) / CDSJpegImage::BufferSize;
        if (!game.position || game.position != test.position || game.writes != test.writes ||
                test.writes != buffers)
            return -5;
        if (memcmp(a, b, game.position))
            return -6;
        Stream expected(a, game.position), rebuilt(b, test.position);
        GameImage reference;
        CDSImage decoded;
        Original<Decode>(0x431b70)(&expected, game.position, &reference);
        CDSJpegImage::DecompressToImage(&rebuilt, test.position, &decoded);
        if (!EqualPixels(reference, decoded) || expected.reads != rebuilt.reads || rebuilt.reads != buffers ||
                expected.position != rebuilt.position || decoded.dimensions != source->dimensions)
            return -7;
        ++stats->count;
        stats->encodedBytes += game.position;
        stats->reads += rebuilt.reads;
        stats->writes += test.writes;
        if (rebuilt.reads > stats->maxReads) stats->maxReads = rebuilt.reads;
        if (test.writes > stats->maxWrites) stats->maxWrites = test.writes;
        return game.position;
    }
}

void* Runtime::MSVCRT::_memset(void* destination, int value, size_t count) {
    return memset(destination, value, count);
}
void* Runtime::MSVCRT::_memcpy(void* destination, void* source, size_t count) {
    return memcpy(destination, source, count);
}
void CDSMemoryException::ThrowBadAlloc(uint bytes) {
    throw bytes;
}
void CDSSimpleException::CDSSimpleException_Throw(uint code, uint index) {
    typedef void (__cdecl *Throw)(uint, uint);
    Original<Throw>(0x434c20)(code, index);
}

extern "C" __declspec(dllexport) int __cdecl Replay(uchar* base, uchar* bytes, uint size,
        IDSImage* game, uchar* output) {
    BindGame(base);
    try {
        Stream input(bytes, size);
        CDSJpegImage image;
        image.Deserialize(&input);
        if (!EqualPixels(*game, image)) return -1;
        for (int y = 0; y < image.dimensions.y; ++y) {
            int width = image.dimensions.x * 3;
            uchar* row = image.pixels.data + y * image.stride;
            memcpy(output + y * width, row, width);
        }
        return input.reads;
    } catch (CDSException* error) {
        error->ReleaseObject();
        return -3;
    } catch (...) {
        return -4;
    }
}

extern "C" __declspec(dllexport) int __cdecl TestEncoders(uchar* base, uchar* bytes, uint size,
        uchar* a, uchar* b, uint capacity, Stats* stats) {
    BindGame(base);
    memset(stats, 0, sizeof(*stats));
    try {
        Stream input(bytes, size);
        CDSJpegImage image;
        image.Deserialize(&input);
        int length = RoundTrip(&image, 75, &image, a, b, capacity, stats);
        if (length <= 0) return length;
        const int quality[] = {1, 37, 75, 96, 100};
        const int extents[][2] = {{1,1}, {1,17}, {17,1}, {8,8}, {15,16}, {16,15},
                                  {16,16}, {17,17}, {31,32}, {32,31}, {89,61}};
        for (uint extent = 0; extent < sizeof(extents) / sizeof(extents[0]); ++extent) {
            IDSImage::Point dimensions(extents[extent][0], extents[extent][1]);
            for (int format = 0; format < CDSRasterBlit::Unknown; ++format) {
                for (char packed = 0; packed <= 1; ++packed) {
                    CDSImage source(dimensions, format, packed);
                    int n = source.ComputeBufferSize(0);
                    for (int j = 0; j < n; ++j)
                        source.pixels.data[j] = static_cast<uchar>(j * 179 + (j >> 2) * 55 + format * 13);
                    for (uint k = 0; k < sizeof(quality) / sizeof(quality[0]); ++k) {
                        length = RoundTrip(&source, quality[k], 0, a, b, capacity, stats);
                        if (length <= 0) return length;
                        for (int j = 0; j < n; ++j)
                            if (source.pixels.data[j] != static_cast<uchar>(j * 179 + (j >> 2) * 55 + format * 13))
                                return -8;
                    }
                }
            }
        }
        return stats->count;
    } catch (CDSException* error) {
        error->ReleaseObject();
        return -9;
    } catch (...) {
        return -10;
    }
}
