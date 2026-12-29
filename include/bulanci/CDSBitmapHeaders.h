#ifndef BULANCI_CDS_BITMAP_HEADERS_H
#define BULANCI_CDS_BITMAP_HEADERS_H
#include <globals.h>

// The BMP file header uses the two-byte packing of the Win32 SDK.
#include <PshPack2.h>
struct BITMAPFILEHEADER {
    WORD bfType;
    DWORD bfSize;
    WORD bfReserved1, bfReserved2;
    DWORD bfOffBits;
};
#include <PopPack.h>
STATIC_ASSERT(sizeof(BITMAPFILEHEADER) == 14);

struct tagBITMAPINFOHEADER {
    DWORD biSize;
    long biWidth, biHeight;
    WORD biPlanes, biBitCount;
    DWORD biCompression, biSizeImage;
    long biXPelsPerMeter, biYPelsPerMeter;
    DWORD biClrUsed, biClrImportant;
};
STATIC_ASSERT(sizeof(BITMAPINFOHEADER) == 40);
#endif
