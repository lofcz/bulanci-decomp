#include "zlib.h"

// !PROLOGUE BEGIN
#include "Runtime.h"
// !PROLOGUE END

// !FUNC 0x0046edc0 BEGIN
/* 46EDC0-46EE02 00042 */
uint zlib::inflateReset(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0046edc0 END

// !FUNC 0x0046ee10 BEGIN
/* 46EE10-46EE59 00049 */
uint zlib::inflateEnd(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0046ee10 END

// !FUNC 0x0046ee60 BEGIN
/* 46EE60-46EF58 000F8 */
uint zlib::inflateInit2(int param_1, int param_2, char* param_3, int param_4) { STUB_BODY(); return 0; }
// !FUNC 0x0046ee60 END

// !FUNC 0x0046ef60 BEGIN
/* 46EF60-46EF7A 0001A */
uint zlib::inflateInit(int stream, char* version, int streamSize) {
    return zlib::inflateInit2(stream, 15, version, streamSize);
}
// !FUNC 0x0046ef60 END

// !FUNC 0x0046ef80 BEGIN
/* 46EF80-46F324 003A4 */
uint zlib::inflate(int* param_1, int param_2) { STUB_BODY(); return 0; }
// !FUNC 0x0046ef80 END

// !FUNC 0x0046f3e0 BEGIN
/* 46F3E0-46F657 00277 */
uint zlib::deflate(int* param_1, uint param_2) { STUB_BODY(); return 0; }
// !FUNC 0x0046f3e0 END

// !FUNC 0x0046f660 BEGIN
/* 46F660-46F71E 000BE */
uint zlib::deflateEnd(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0046f660 END

// !FUNC 0x004702c0 BEGIN
/* 4702C0-4704BA 001FA */
uint zlib::deflateInit2(int param_1, uint param_2, int param_3, int param_4, int param_5, uint param_6, char* param_7, int param_8) { STUB_BODY(); return 0; }
// !FUNC 0x004702c0 END

// !FUNC 0x004704c0 BEGIN
/* 4704C0-4704E5 00025 */
uint zlib::deflateInit(int stream, uint level, char* version, int streamSize) {
    return zlib::deflateInit2(stream, level, 8, 15, 8, 0, version, streamSize);
}
// !FUNC 0x004704c0 END

// !FUNC 0x004704f0 BEGIN
/* 4704F0-47056D 0007D */
uchar zlib::inflate_blocks_reset(int* param_1, int param_2, int* param_3) { STUB_BODY(); return 0; }
// !FUNC 0x004704f0 END

// !FUNC 0x00470570 BEGIN
/* 470570-470617 000A7 */
int* zlib::inflate_blocks_new(int param_1, int param_2, int param_3) { STUB_BODY(); return 0; }
// !FUNC 0x00470570 END

// !FUNC 0x00470620 BEGIN
/* 470620-47109B 00A7B */
uchar zlib::inflate_blocks(uint* param_1, int* param_2, int param_3) { STUB_BODY(); return 0; }
// !FUNC 0x00470620 END

// !FUNC 0x004710e0 BEGIN
/* 4710E0-47111F 0003F */
uint zlib::inflate_blocks_free(int* param_1, int param_2) { STUB_BODY(); return 0; }
// !FUNC 0x004710e0 END

// !FUNC 0x00471260 BEGIN
/* 471260-471273 00013 */
int* zlib::zcalloc(uint opaque, size_t count, size_t size) {
    return static_cast<int*>(Runtime::MSVCRT::_calloc(count, size));
}
// !FUNC 0x00471260 END

// !FUNC 0x00471290 BEGIN
/* 471290-4712FE 0006E */
uchar zlib::init_block(uint param_1, int param_2) { STUB_BODY(); return 0; }
// !FUNC 0x00471290 END

// !FUNC 0x004733d0 BEGIN
/* 4733D0-4733E6 00016 */
// zlib 1.1.3 infcodes.c:inflate_codes_free(c, z)
//   void inflate_codes_free(c, z) { ZFREE(z, c); }
// ZFREE expands to `(*z->zfree)(z->opaque, c)` -- a function-pointer call
// through the z_stream_s.zfree slot (+0x24) with z->opaque (+0x28) as the
// first arg.  22 bytes EXACT.
void zlib::inflate_codes_free(uint param_1, int param_2) {
    typedef void (__cdecl *zfree_t)(void*, void*);
    zfree_t zf       = *(zfree_t*)(param_2 + 0x24);
    void   *opaque   = *(void**)(param_2 + 0x28);
    zf(opaque, (void*)param_1);
}
// !FUNC 0x004733d0 END

