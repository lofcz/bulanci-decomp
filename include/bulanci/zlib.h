#ifndef ZLIB
#define ZLIB

#include <globals.h>

class zlib {
public:
    struct Stream {
        const void* next_in;
        uint avail_in;
        ulong total_in;
        void* next_out;
        uint avail_out;
        ulong total_out;
        const char* message;
        void* state;
        void* (__cdecl *allocate)(void*, uint, uint);
        void (__cdecl *release)(void*, void*);
        void* opaque;
        int dataType;
        ulong adler;
        ulong reserved;
    };

    enum { Finish = 4, StreamEnd = 1, BufferError = -5, BestCompression = 9 };

	// !DECL 0x0046edc0 BEGIN
	/* 46EDC0 */ static int inflateReset(Stream* stream);
	// !DECL 0x0046edc0 END
	// !DECL 0x0046ee10 BEGIN
	/* 46EE10 */ static int inflateEnd(Stream* stream);
	// !DECL 0x0046ee10 END
	// !DECL 0x0046ee60 BEGIN
	/* 46EE60 */ static int inflateInit2(Stream* stream, int windowBits, const char* version, int streamSize);
	// !DECL 0x0046ee60 END
	// !DECL 0x0046ef60 BEGIN
	/* 46EF60 */ static int inflateInit(Stream* stream, const char* version, int streamSize);
	// !DECL 0x0046ef60 END
	// !DECL 0x0046ef80 BEGIN
	/* 46EF80 */ static int inflate(Stream* stream, int flush);
	// !DECL 0x0046ef80 END
	// !DECL 0x0046f3e0 BEGIN
	/* 46F3E0 */ static int deflate(Stream* stream, int flush);
	// !DECL 0x0046f3e0 END
	// !DECL 0x0046f660 BEGIN
	/* 46F660 */ static int deflateEnd(Stream* stream);
	// !DECL 0x0046f660 END
	// !DECL 0x004702c0 BEGIN
	/* 4702C0 */ static int deflateInit2(Stream* stream, int level, int method, int windowBits, int memoryLevel, int strategy, const char* version, int streamSize);
	// !DECL 0x004702c0 END
	// !DECL 0x004704c0 BEGIN
	/* 4704C0 */ static int deflateInit(Stream* stream, int level, const char* version, int streamSize);
	// !DECL 0x004704c0 END
	// !DECL 0x004704f0 BEGIN
	/* 4704F0 */ static uchar inflate_blocks_reset(int* param_1, int param_2, int* param_3);
	// !DECL 0x004704f0 END
	// !DECL 0x00470570 BEGIN
	/* 470570 */ static int* inflate_blocks_new(int param_1, int param_2, int param_3);
	// !DECL 0x00470570 END
	// !DECL 0x00470620 BEGIN
	/* 470620 */ static uchar inflate_blocks(uint* param_1, int* param_2, int param_3);
	// !DECL 0x00470620 END
	// !DECL 0x004710e0 BEGIN
	/* 4710E0 */ static uint inflate_blocks_free(int* param_1, int param_2);
	// !DECL 0x004710e0 END
	// !DECL 0x00471260 BEGIN
	/* 471260 */ static int* zcalloc(uint param_1, size_t param_2, size_t param_3);
	// !DECL 0x00471260 END
	// !DECL 0x00471290 BEGIN
	/* 471290 */ uchar init_block(uint param_1, int param_2);
	// !DECL 0x00471290 END
	// !DECL 0x004733d0 BEGIN
	/* 4733D0 */ static void inflate_codes_free(uint param_1, int param_2);
	// !DECL 0x004733d0 END
};

#endif
