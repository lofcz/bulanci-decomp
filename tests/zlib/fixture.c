#include <zlib.h>
#include <stdio.h>
#include <string.h>

#define CHECK(expr) do { \
    if (!(expr)) { \
        fprintf(stderr, "fixture.c line %d failed %s\n", __LINE__, #expr); \
        return 1; \
    } \
} while (0)

static int check_stream(int level, const char* input, const char* output) {
    Byte raw[4096], encoded[8192], decoded[4096];
    z_stream writer = {0}, reader = {0};
    FILE* file;
    unsigned size;
    int corrupt;

    CHECK(fopen_s(&file, input, "rb") == 0);
    size = fread(raw, 1, sizeof raw, file);
    CHECK(feof(file) && !ferror(file));
    CHECK(fclose(file) == 0);

    CHECK(deflateInit(&writer, level) == Z_OK);
    writer.next_in = raw;
    writer.avail_in = size;
    writer.next_out = encoded;
    writer.avail_out = sizeof encoded;
    CHECK(deflate(&writer, Z_FINISH) == Z_STREAM_END);
    CHECK(writer.avail_in == 0 && writer.total_out >= 6);
    CHECK(deflateEnd(&writer) == Z_OK);
    CHECK(fopen_s(&file, output, "wb") == 0);
    CHECK(fwrite(encoded, 1, writer.total_out, file) == writer.total_out);
    CHECK(fclose(file) == 0);

    CHECK(inflateInit(&reader) == Z_OK);
    for (corrupt = 0; corrupt <= 1; ++corrupt) {
        if (corrupt) {
            CHECK(inflateReset(&reader) == Z_OK);
            CHECK(reader.total_in == 0 && reader.total_out == 0);
            encoded[writer.total_out - 1] ^= 1;
        }
        reader.next_in = encoded;
        reader.avail_in = writer.total_out;
        reader.next_out = decoded;
        reader.avail_out = sizeof decoded;
        CHECK(inflate(&reader, Z_FINISH) == (corrupt ? Z_DATA_ERROR : Z_STREAM_END));
        CHECK(reader.avail_in == 0 && reader.total_out == size);
        CHECK(memcmp(raw, decoded, size) == 0);
    }
    CHECK(inflateEnd(&reader) == Z_OK);
    return 0;
}

int main(void) {
    CHECK(check_stream(0, "stored.raw", "stored.z") == 0);
    CHECK(check_stream(1, "fixed.raw", "fixed.z") == 0);
    CHECK(check_stream(9, "dynamic.raw", "dynamic.z") == 0);
    return 0;
}
