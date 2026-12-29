#ifndef _C_D_S_BLIT
#define _C_D_S_BLIT

#include <globals.h>

class CDSBlit {
public:
	// !DECL 0x00445740 BEGIN
	/* 445740 */ static void FillColumn16(int x, int y, int endY, void* plane, int stride, uint color, int alpha);
	// !DECL 0x00445740 END
	// !DECL 0x00445900 BEGIN
	/* 445900 */ static void FillColumn24(int x, int y, int endY, void* plane, int stride, uint color, int alpha);
	// !DECL 0x00445900 END
	// !DECL 0x00445a70 BEGIN
	/* 445A70 */ static void FillColumn32(int x, int y, int endY, void* plane, int stride, uint color, int alpha);
	// !DECL 0x00445a70 END
	// !DECL 0x00445bd0 BEGIN
	/* 445BD0 */ static void FillSpan16(int x, int y, int endX, void* plane, int stride, uint color, int alpha);
	// !DECL 0x00445bd0 END
	// !DECL 0x00445da0 BEGIN
	/* 445DA0 */ static void FillSpan24(int x, int y, int endX, void* plane, int stride, uint color, int alpha);
	// !DECL 0x00445da0 END
	// !DECL 0x00445f10 BEGIN
	/* 445F10 */ static void FillSpan32(int x, int y, int endX, void* plane, int stride, uint color, int alpha);
	// !DECL 0x00445f10 END
	// !DECL 0x00446060 BEGIN
	/* 446060 */ static void FillRect16(const RECT* area, void* plane, int stride, uint color, int alpha);
	// !DECL 0x00446060 END
	// !DECL 0x00446250 BEGIN
	/* 446250 */ static void FillRect24(const RECT* area, void* plane, int stride, uint color, int alpha);
	// !DECL 0x00446250 END
	// !DECL 0x004463e0 BEGIN
	/* 4463E0 */ static void FillRect32(const RECT* area, void* plane, int stride, uint color, int alpha);
	// !DECL 0x004463e0 END
};

#endif
