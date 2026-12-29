#include "_Globals.h"

// !PROLOGUE BEGIN
#include <zlib.h>
// !PROLOGUE END

#include "CDSStreamException.h"
#include "CBulanci.h"
#include <stddef.h>
#include <stdlib.h>

// !FUNC 0x0040ace0 BEGIN
int _Globals::RandomRange(int lower, int upper) {
    return lower + rand() * (upper - lower + 1) / (RAND_MAX + 1);
}
// !FUNC 0x0040ace0 END

// !FUNC 0x00422500 BEGIN
/* 422500-422541 00041 */
int _Globals::ComputeSpatialPan(const RECT* bounds) {
    int center = (bounds->left + bounds->right) / 2;
    if (center > 800)
        center = 800;
    else if (center < 0)
        center = 0;
    return center * 3000 / 800 - 1500;
}
// !FUNC 0x00422500 END

// !FUNC 0x00430270 BEGIN
/* 430270-4302DE 0006E */
void _Globals::RaiseStreamException(uint error, IDSStream* stream) {
    throw new CDSStreamException(error, stream);
}
// !FUNC 0x00430270 END

// !FUNC 0x00434e30 BEGIN
/* 434E30-434EDA 000AA */
uint _Globals::CDSGZipStream_Decompress_static(void* output, const void* input,
                                                 uint* outputSize, uint inputSize) {
    z_stream stream;
    stream.next_in = const_cast<Bytef*>(static_cast<const Bytef*>(input));
    stream.avail_in = inputSize;
    stream.next_out = static_cast<Bytef*>(output);
    stream.avail_out = *outputSize;
    stream.zalloc = 0;
    stream.zfree = 0;
    stream.opaque = 0;
    int result = inflateInit(&stream);
    if (result == Z_OK) {
        result = inflate(&stream, Z_FINISH);
        if (result != Z_STREAM_END) {
            inflateEnd(&stream);
            if (result == Z_OK)
                result = Z_BUF_ERROR;
        } else {
            *outputSize = stream.total_out;
            result = inflateEnd(&stream);
        }
    }
    return result;
}
// !FUNC 0x00434e30 END

// !FUNC 0x00434ee0 BEGIN
/* 434EE0-434F8C 000AC */
uint _Globals::CDSGZipStream_Compress_static(void* output, const void* input,
                                                 uint* outputSize, uint inputSize) {
    z_stream stream;
    stream.next_in = const_cast<Bytef*>(static_cast<const Bytef*>(input));
    stream.avail_in = inputSize;
    stream.next_out = static_cast<Bytef*>(output);
    stream.avail_out = *outputSize;
    stream.zalloc = 0;
    stream.zfree = 0;
    stream.opaque = 0;
    int result = deflateInit(&stream, Z_BEST_COMPRESSION);
    if (result == Z_OK) {
        result = deflate(&stream, Z_FINISH);
        if (result != Z_STREAM_END) {
            deflateEnd(&stream);
            if (result == Z_OK)
                result = Z_BUF_ERROR;
        } else {
            *outputSize = stream.total_out;
            result = deflateEnd(&stream);
        }
    }
    return result;
}
// !FUNC 0x00434ee0 END

