// Isolated x86 JPEG test adapter. Both codecs use the same stream contract.
#include "CDSJpegImage.h"
#include "image_probe.h"
#include <jerror.h>

namespace {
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
            if (memcmp(a.pixels.get() + y * a.stride, b.pixels.get() + y * b.stride, a.dimensions.x * 3))
                return false;
        return true;
    }

    struct Stats {
        uint count, encodedBytes, reads, writes, maxReads, maxWrites;
    };

    typedef void (__cdecl *Encode)(IDSStream*, IDSImage*, int);
    typedef void (__cdecl *Decode)(IDSStream*, int, IDSImage*);
    typedef void (__thiscall *Blit)(IDSImage*, const RECT*, IDSImage*, const RECT*, const IDSImage::BlitOptions*);

    // Keep the executable's actual bytes and blit its decoded output while
    // the owning GameImage is alive. The DLL is only the independent oracle.
    struct Capture {
        uchar* bytes;
        uint capacity, used;
        IDSImage** pages;
        int count, page, x, y, band;

        void append(const void* src, uint size) {
            if (size > capacity - used) throw 8;
            memcpy(bytes + used, src, size);
            used += size;
        }

        void add(const Stream& encoded, IDSImage& image, CDSRasterBlit::Format format, int stride, int quality) {
            int width = image.dimensions.x, height = image.dimensions.y;
            if (image.format != CDSRasterBlit::BGR24 || !image.pixels.get() ||
                    width <= 0 || height <= 0 || width > 796 || height > 596 ||
                    image.stride != ((3 * width + 3) & ~3)) throw 9;
            if (x + width + 4 > 800) { x = 0; y += band; band = 0; }
            if (y + height + 4 > 600) { ++page; x = y = band = 0; }
            if (page >= count) throw 10;
            RECT area = {x + 2, y + 2, x + width + 2, y + height + 2};
            Original<Blit>(0x4368d0)(pages[page], &area, &image, 0, 0);
            const int header[] = {width, height, format, stride, quality, page, x, y,
                                  static_cast<int>(encoded.position)};
            append(header, sizeof(header));
            append(encoded.bytes, encoded.position);
            for (int row = 0; row < height; ++row)
                append(image.pixels.get() + row * image.stride, width * 3);
            x += width + 4;
            if (height + 4 > band) band = height + 4;
        }
    };
    STATIC_ASSERT(sizeof(Capture) == 9 * sizeof(uint));

    // Compare the byte stream and then decode it with both implementations.
    int RoundTrip(IDSImage* source, int quality, CDSJpegImage* object, uchar* a, uchar* b,
                  uint capacity, Stats* stats, Capture* capture) {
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
        capture->add(game, reference, source->format, source->stride, quality);
        ++stats->count;
        stats->encodedBytes += game.position;
        stats->reads += rebuilt.reads;
        stats->writes += test.writes;
        if (rebuilt.reads > stats->maxReads) stats->maxReads = rebuilt.reads;
        if (test.writes > stats->maxWrites) stats->maxWrites = test.writes;
        return game.position;
    }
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
            uchar* row = game->pixels.get() + y * game->stride;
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
        uchar* a, uchar* b, uint capacity, Stats* stats, Capture* capture) {
    BindGame(base);
    memset(stats, 0, sizeof(*stats));
    try {
        Stream input(bytes, size);
        CDSJpegImage image;
        image.Deserialize(&input);
        int length = RoundTrip(&image, 75, &image, a, b, capacity, stats, capture);
        if (length <= 0) return length;
        const int quality[] = {1, 37, 75, 96, 100};
        const int extents[][2] = {{1,1}, {1,17}, {17,1}, {8,8}, {15,16}, {16,15},
                                  {16,16}, {17,17}, {31,32}, {32,31}, {89,61}};
        for (uint extent = 0; extent < sizeof(extents) / sizeof(extents[0]); ++extent) {
            IDSImage::Point dimensions(extents[extent][0], extents[extent][1]);
            for (int format = 0; format < CDSRasterBlit::InvalidFormat; ++format) {
                const CDSRasterBlit::Format type = static_cast<CDSRasterBlit::Format>(format);
                for (int packed = 0; packed <= 1; ++packed) {
                    CDSImage source(dimensions, type, packed != 0);
                    int n = source.ComputeBufferSize(false);
                    for (int j = 0; j < n; ++j)
                        source.pixels.get()[j] = static_cast<uchar>(j * 179 + (j >> 2) * 55 + format * 13);
                    for (uint k = 0; k < sizeof(quality) / sizeof(quality[0]); ++k) {
                        length = RoundTrip(&source, quality[k], 0, a, b, capacity, stats, capture);
                        if (length <= 0) return length;
                        for (int j = 0; j < n; ++j)
                            if (source.pixels.get()[j] != static_cast<uchar>(j * 179 + (j >> 2) * 55 + format * 13))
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

namespace {
    // Take the calling convention and parameter types from the IJG declarations.
    template<class T> T Game(uint va, T) { return Original<T>(va); }

    bool CodecError(CDSException* error, CDSException::Error code = CDSException::CorruptJpeg,
                    GameText::Id message = GameText::InvalidJpeg) {
        bool expected = error->GetErrorCode() == code && error->GetMessageId() == message;
        error->ReleaseObject();
        return expected;
    }

    // Fail on the second full buffer, using CDSEasyMemStream's fixed-capacity
    // error. Record the source plane before unwinding through jpeg_write_scanlines.
    struct FullStream : Stream {
        IDSImage& image;
        FullStream(uchar* output, IDSImage& source) : Stream(output, CDSJpegImage::BufferSize), image(source) {}
        void WriteBytes(const void* buffer, uint count) {
            if (count != size) throw 13;
            if (!writes) return Stream::WriteBytes(buffer, count);
            memcpy(bytes + size, image.pixels.get(), image.stride * image.dimensions.y);
            CDSSimpleException::Throw(CDSException::QueueOverflow, GameText::QueueOverflow);
        }
    };

    uchar Sample(int index) { return static_cast<uchar>(index * 179 + (index >> 2) * 55); }

    // Exercise restart markers and the virtual coefficient arrays with the
    // same input as tests/jpeg/roundtrip.cpp. A one-channel stream also reaches
    // the engine's explicit component check after a successful IJG header.
    void Compress(Stream& output, bool optimize, bool gray) {
        jpeg_error_mgr errors;
        jpeg_compress_struct c = {};
        c.err = Game(0x431590, CDSJpegImage::InitErrors)(&errors);
        Game(0x45ecc0, jpeg_CreateCompress)(&c, JPEG_LIB_VERSION, sizeof(c));
        Game(0x431510, CDSJpegImage::BindDestination)(&c, &output);
        const int width = 257, height = 193;
        c.image_width = width;
        c.image_height = height;
        c.input_components = gray ? 1 : 3;
        c.in_color_space = gray ? JCS_GRAYSCALE : JCS_RGB;
        Game(0x45f6e0, jpeg_set_defaults)(&c);
        Game(0x45f230, jpeg_set_quality)(&c, 90, TRUE);
        c.optimize_coding = optimize;
        c.restart_interval = 7;
        Game(0x45eee0, jpeg_start_compress)(&c, TRUE);
        for (int y = 0; y < height; ++y) {
            uchar pixels[width * 3];
            for (int x = 0; x < width; ++x) {
                int light = ((x * 3 + y * 5) & 31) + (((x / 8 + y / 8) & 1) * 22);
                pixels[x * 3] = static_cast<uchar>(20 + x * 175 / width + light);
                pixels[x * 3 + 1] = static_cast<uchar>(10 + y * 175 / height + light);
                pixels[x * 3 + 2] = static_cast<uchar>(190 - x * 130 / width + light);
            }
            JSAMPROW row = pixels;
            if (Game(0x45ef60, jpeg_write_scanlines)(&c, &row, 1) != 1) throw 11;
        }
        Game(0x45edf0, jpeg_finish_compress)(&c);
        Game(0x45d1a0, jpeg_destroy)(reinterpret_cast<j_common_ptr>(&c));
        if (c.mem || output.writes < 2) throw 12;
    }
}

extern "C" __declspec(dllexport) void* __cdecl DllDestroy() {
    return reinterpret_cast<void*>(jpeg_destroy);
}

extern "C" __declspec(dllexport) int __cdecl TestFullStream(int dll, uchar* output, uint capacity) {
    CDSImage image(IDSImage::Point(257, 193), CDSRasterBlit::BGR24, false);
    FullStream stream(output, image);
    const int size = image.stride * image.dimensions.y;
    if (stream.size + size > capacity) return -1;
    uchar* pixels = image.pixels.get();
    for (int i = 0; i < size; ++i) pixels[i] = Sample(i);
    try {
        Encode encode = dll ? CDSJpegImage::CompressFromImage : Original<Encode>(0x431e50);
        encode(&stream, &image, 100);
        return -2;
    } catch (CDSException* e) {
        if (!CodecError(e, CDSException::QueueOverflow, GameText::QueueOverflow) ||
            stream.writes != 1 || stream.position != stream.size)
            return -3;
    } catch (...) {
        return -4;
    }
    // The failed scan stays RGB. All other rows and all alignment bytes must
    // remain untouched. Compare both the callback snapshot and the final plane.
    if (memcmp(pixels, output + stream.size, size)) return -5;
    int scan = -1;
    for (int i = 0; i < size; ++i) {
        int row = i / image.stride, col = i % image.stride;
        if (scan < 0 && pixels[i] != Sample(i)) scan = row;
        bool active = row == scan && col < 3 * image.dimensions.x;
        if (pixels[i] != Sample(active ? i + 2 - 2 * (col % 3) : i)) return -6;
    }
    return scan + 1;
}

extern "C" __declspec(dllexport) int __cdecl TestCallbacks(uchar* a, uint capacity, Capture* capture) {
    try {
        GameImage decoded[2];
        uint firstSize = 0;
        for (int i = 0; i < 3; ++i) {
            Stream output(a, capacity);
            Compress(output, i == 1, i == 2);
            const uint prefix = 9;
            if (output.position > capacity - prefix) return -1;
            memmove(a + prefix, a, output.position);
            memset(a, 0x7d, prefix);
            Stream input(a, output.position + prefix);
            input.position = prefix;
            if (i == 2) {
                GameImage gray;
                try {
                    Original<Decode>(0x431b70)(&input, output.position, &gray);
                    return -2;
                } catch (CDSException* e) {
                    if (!CodecError(e) || gray.pixels.get()) return -3;
                }
                continue;
            }
            Original<Decode>(0x431b70)(&input, output.position, &decoded[i]);
            if (input.position != input.size || input.reads != output.writes) return -4;
            for (uint j = 0; j < prefix; ++j) if (a[j] != 0x7d) return -5;
            if (!i) firstSize = output.position;
            else if (output.position >= firstSize || !EqualPixels(decoded[0], decoded[1])) return -6;
            output.bytes += prefix;
            capture->add(output, decoded[i], CDSRasterBlit::BGR24, 257 * 3, 90);
        }
        // A missing start marker fails in IJG itself. A zero width fails in
        // the encoder before it can touch a scanline.
        uchar badHeader[] = {0, 0, 0, 0};
        Stream invalid(badHeader, sizeof(badHeader));
        GameImage target;
        try {
            Original<Decode>(0x431b70)(&invalid, sizeof(badHeader), &target);
            return -7;
        } catch (CDSException* e) {
            if (!CodecError(e) || target.pixels.get()) return -8;
        }
        CDSImage empty(IDSImage::Point(1, 1), CDSRasterBlit::BGR24, false);
        empty.dimensions.x = 0;
        Stream output(a, capacity);
        try {
            Original<Encode>(0x431e50)(&output, &empty, 75);
            return -9;
        } catch (CDSException* e) {
            if (!CodecError(e) || output.position) return -10;
        }
        jpeg_error_mgr errors;
        jpeg_decompress_struct d = {};
        d.err = Game(0x431590, CDSJpegImage::InitErrors)(&errors);
        Game(0x45e6a0, jpeg_CreateDecompress)(&d, JPEG_LIB_VERSION, sizeof(d));
        j_common_ptr common = reinterpret_cast<j_common_ptr>(&d);
        jpeg_memory_mgr* memory = d.mem;
        uchar* marker = static_cast<uchar*>(memory->alloc_small(common, JPOOL_PERMANENT, 1));
        *marker = 42;
        memory->alloc_large(common, JPOOL_IMAGE, 65537);
        Game(0x45d160, jpeg_abort)(common);
        if (d.mem != memory || *marker != 42) return -11;
        try {
            Game(0x45ec10, jpeg_start_decompress)(&d);
            return -12;
        } catch (CDSException* e) {
            if (!CodecError(e) || errors.msg_code != JERR_BAD_STATE || d.mem || d.global_state) return -13;
        }
        Game(0x45e790, jpeg_destroy_decompress)(&d);
        return 4;
    } catch (CDSException* e) {
        e->ReleaseObject();
        return -14;
    } catch (...) {
        return -15;
    }
}
