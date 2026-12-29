// Exercise IJG directly with the engine's stream, memory and error callbacks.
#include "CDSJpegImage.h"
#include "CDSMemoryException.h"
#include "CDSSimpleException.h"
#include "IDSStream.h"
#include <jerror.h>
#include <string.h>

extern "C" int __cdecl printf(const char*, ...);

struct CodecError { CDSException::Error code; GameText::Id index; };

// Stop at the exception boundary. The standalone codec has no game UI.
void CDSSimpleException::Throw(Error code, GameText::Id index) {
    CodecError error = { code, index };
    throw error;
}

void CDSMemoryException::ThrowBadAlloc(uint) { throw "allocation failed"; }

static void check(bool passed, const char* message) {
    if (!passed) throw message;
}

struct Stream : IDSStream {
    uchar data[65536];
    uint pos, reads, writes;

    CDSClassRegistry* GetInterfaceTypeInfo() { throw "type lookup"; }
    CDSObject* GetOwner() { throw "owner lookup"; }
    void ReleaseObject() { throw "release of borrowed stream"; }
    void ReadBytes(void* buffer, uint size) {
        check(size <= sizeof(data) - pos, "overread");
        memcpy(buffer, data + pos, size);
        pos += size;
        ++reads;
    }
    void WriteBytes(const void* buffer, uint size) {
        check(size <= sizeof(data) - pos, "overflow");
        memcpy(data + pos, buffer, size);
        pos += size;
        ++writes;
    }
    void Seek(longlong offset, int origin) {
        check(origin == SeekFromStart && offset >= 0 && offset <= sizeof(data), "bad seek");
        pos = static_cast<uint>(offset);
    }
    longlong TellPosition() { return pos; }
    longlong GetSize() { return sizeof(data); }
    void SetSize(longlong) { throw "resize"; }
    void Flush() {}
    void LockRegion(longlong, longlong) { throw "lock"; }
    void UnlockRegion(longlong, longlong) { throw "unlock"; }
    CDsString GetStreamName() { throw "name lookup"; }
    void Close() { throw "close of borrowed stream"; }
};

enum { Width = 257, Height = 193, Stride = Width * 3 };
static uchar pixels[Height][Stride], baseline[Height][Stride];

static uint roundtrip(bool optimize) {
    Stream stream;
    stream.reads = stream.writes = stream.pos = 0;
    const char prefix[] = "embedded";
    stream.WriteBytes(prefix, sizeof(prefix));
    stream.writes = 0;
    jpeg_error_mgr errors;
    jpeg_compress_struct c = {};
    c.err = CDSJpegImage::InitErrors(&errors);
    jpeg_create_compress(&c);
    CDSJpegImage::BindDestination(&c, &stream);
    c.image_width = Width;
    c.image_height = Height;
    c.input_components = 3;
    c.in_color_space = JCS_RGB;
    jpeg_set_defaults(&c);
    jpeg_set_quality(&c, 90, TRUE);
    c.optimize_coding = optimize;
    c.restart_interval = 7;
    jpeg_start_compress(&c, TRUE);
    while (c.next_scanline < Height) {
        JSAMPROW row = pixels[c.next_scanline];
        check(jpeg_write_scanlines(&c, &row, 1) == 1, "encoder suspended");
    }
    jpeg_finish_compress(&c);
    jpeg_destroy_compress(&c);
    const uint end = stream.pos;
    const uint length = end - sizeof(prefix);
    check(!memcmp(prefix, stream.data, sizeof(prefix)), "prefix overwritten");
    check(stream.writes > 1 && !c.mem, "encoder buffers");
    stream.Seek(sizeof(prefix), IDSStream::SeekFromStart);
    jpeg_decompress_struct d = {};
    d.err = CDSJpegImage::InitErrors(&errors);
    jpeg_create_decompress(&d);
    CDSJpegImage::BindSource(&d, &stream, length);
    stream.Seek(0, IDSStream::SeekFromStart);  // InitSource must restore the embedded offset.
    check(jpeg_read_header(&d, TRUE) == JPEG_HEADER_OK && d.restart_interval == 7, "header");
    check(jpeg_start_decompress(&d) && d.output_width == Width &&
          d.output_height == Height && d.output_components == 3, "dimensions");
    uint error = 0;
    while (d.output_scanline < Height) {
        const uint y = d.output_scanline;
        uchar decoded[Stride];
        JSAMPROW row = decoded;
        check(jpeg_read_scanlines(&d, &row, 1) == 1, "decoder suspended");
        if (optimize)
            check(!memcmp(decoded, baseline[y], Stride), "Huffman optimization changed pixels");
        else
            memcpy(baseline[y], decoded, Stride);
        for (int i = 0; i < Stride; ++i) {
            int delta = pixels[y][i] - decoded[i];
            error += delta < 0 ? -delta : delta;
        }
    }
    check(jpeg_finish_decompress(&d) && error < 10 * sizeof(pixels), "pixel roundtrip");
    jpeg_destroy_decompress(&d);
    check(!d.mem && stream.pos == end && stream.reads == stream.writes, "decoder buffers");
    printf("Optimized %d, %u bytes, %u transfers\n", optimize, length, stream.reads);
    return length;
}

static void cleanup() {
    jpeg_error_mgr errors;
    jpeg_decompress_struct d = {};
    d.err = CDSJpegImage::InitErrors(&errors);
    jpeg_create_decompress(&d);
    j_common_ptr common = reinterpret_cast<j_common_ptr>(&d);
    jpeg_memory_mgr* memory = d.mem;
    uchar* marker = static_cast<uchar*>(memory->alloc_small(common, JPOOL_PERMANENT, 1));
    *marker = 42;
    memory->alloc_large(common, JPOOL_IMAGE, 65537);
    jpeg_abort_decompress(&d);
    check(d.mem == memory && *marker == 42, "abort lost permanent pool");
    try {
        jpeg_start_decompress(&d);  // No header has been read.
        throw "accepted invalid decoder state";
    } catch (CodecError e) {
        check(e.code == CDSException::CorruptJpeg && e.index == GameText::InvalidJpeg &&
              errors.msg_code == JERR_BAD_STATE, "error mapping");
        check(!d.mem && !d.global_state, "error cleanup");
    }
    jpeg_destroy_decompress(&d);
}

int main() {
    for (int y = 0; y < Height; ++y)
        for (int x = 0; x < Width; ++x) {
            const int light = ((x * 3 + y * 5) & 31) + (((x / 8 + y / 8) & 1) * 22);
            pixels[y][3*x] = static_cast<uchar>(20 + x * 175 / Width + light);
            pixels[y][3*x+1] = static_cast<uchar>(10 + y * 175 / Height + light);
            pixels[y][3*x+2] = static_cast<uchar>(190 - x * 130 / Width + light);
        }
    try {
        const uint standard = roundtrip(false);
        check(roundtrip(true) < standard, "optimized tables did not reduce fixture size");
        cleanup();
        return 0;
    } catch (const char* reason) {
        printf("Failed %s\n", reason);
    } catch (CodecError e) {
        printf("Unexpected engine error %u, %u\n", e.code, e.index);
    }
    return 1;
}
