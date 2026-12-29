#ifndef BULANCI_CDS_BITMAP_HEADERS_H
#define BULANCI_CDS_BITMAP_HEADERS_H
#include <globals.h>

#define BI_RGB 0L

#include <PshPack2.h>
typedef struct tagBITMAPFILEHEADER {
    WORD bfType;
    DWORD bfSize;
    WORD bfReserved1, bfReserved2;
    DWORD bfOffBits;
} BITMAPFILEHEADER;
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

typedef struct tagRGBQUAD {
    BYTE rgbBlue, rgbGreen, rgbRed, rgbReserved;
} RGBQUAD;

typedef struct tagBITMAPINFO {
    BITMAPINFOHEADER bmiHeader;
    RGBQUAD bmiColors[1];
} BITMAPINFO;

STATIC_ASSERT(sizeof(RGBQUAD) == 4);
STATIC_ASSERT(sizeof(BITMAPINFO) == 44);

#endif
