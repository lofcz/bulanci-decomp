// Host equivalents of the Win32 types used by CDSRasterBlit.h.
#ifndef BULANCI_PORTABLE_RASTER_GLOBALS_H
#define BULANCI_PORTABLE_RASTER_GLOBALS_H
#define __cdecl
typedef unsigned char uchar;
typedef unsigned int uint;
struct RECT { int left, top, right, bottom; };
typedef char CheckRasterLayout[sizeof(RECT) == 16 && sizeof(uint) == 4 ? 1 : -1];
#endif
