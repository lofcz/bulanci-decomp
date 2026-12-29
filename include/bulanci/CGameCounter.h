#ifndef _C_GAME_COUNTER
#define _C_GAME_COUNTER

#include "CDSView.h"
#include "CDSBitmap.h"

class CGameCounter : public CDSView {
    CDSImage::RasterRef counters[2];
    CDSBitmap* children[4];
public:
    // !DECL 0x00410e20 BEGIN
    explicit CGameCounter(CDSImage::Raster* background);
    // !DECL 0x00410e20 END
	// !DECL 0x0040bce0 BEGIN

	// !DECL 0x0040bce0 END
	// !DECL 0x0040b140 BEGIN
	/* 40B140 */ virtual void OnEvent(ushort message, uint index, uint data);
	// !DECL 0x0040b140 END
	// !DECL 0x0040bc20 BEGIN
	/* 40BC20 */ CGameCounter();
	// !DECL 0x0040bc20 END
	// !DECL 0x0040bca0 BEGIN
	/* 40BCA0 */ virtual ClassRegEntry* GetObjectClassTable();
	// !DECL 0x0040bca0 END
	// !DECL 0x0040bcb0 BEGIN
	// !DECL 0x0040bcb0 END
	// !DECL 0x0040bcc0 BEGIN
	// !DECL 0x0040bcc0 END
	// !DECL 0x0040bcd0 BEGIN
	// !DECL 0x0040bcd0 END
	// !DECL 0x0040ef40 BEGIN
	// !DECL 0x0040ef40 END
	// !DECL 0x0040eed0 BEGIN
	static void* __cdecl CreateObject();
	// !DECL 0x0040eed0 END
};
STATIC_ASSERT(sizeof(CGameCounter) == 0x80);

#endif
