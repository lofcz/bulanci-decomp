#pragma once

#include <globals.h>

namespace CDSRasterBlit {
    enum Format {
        Indexed1, Indexed2, Indexed4, Indexed8, RGB565, BGR24, BGRA32,
        InvalidFormat, FormatCount
    };
    enum {
        TableSize = FormatCount * FormatCount,
        MaxPaletteEntries = 256,
        RgbMask = 0x00ffffff,
        FullOpacity = 0x00ffffff
    };

    inline int TableIndex(int sourceFormat, int destinationFormat) {
        return sourceFormat * FormatCount + destinationFormat;
    }

    inline uint UnpackRGB565(uint pixel) {
        return ((pixel & 0xf800) << 8) | ((pixel & 0x07e0) << 5) | ((pixel & 0x001f) << 3);
    }

    inline uint PackRGB565(uint color) {
        return ((color >> 8) & 0xf800) | ((color >> 5) & 0x07e0) | ((color >> 3) & 0x001f);
    }

    typedef void __cdecl Opaque(const RECT* destination, const RECT* source,
        void* destinationPlane, const void* sourcePlane, int sourceStride, int destinationStride,
        const void* sourcePalette, const void* destinationPalette);

    typedef void __cdecl Keyed(const RECT* destination, const RECT* source,
        void* destinationPlane, const void* sourcePlane, int sourceStride, int destinationStride,
        const void* sourcePalette, uint key);

    typedef void __cdecl Opacity(const RECT* destination, const RECT* source,
        void* destinationPlane, const void* sourcePlane, int sourceStride, int destinationStride,
        const void* sourcePalette, uint key, uint opacity);

    typedef void __cdecl Mask(const RECT* destination, const RECT* source,
        void* destinationPlane, const void* sourcePlane, int sourceStride, int destinationStride,
        const void* sourcePalette, uint key, const uchar* mask, int maskStride);

    typedef void __cdecl MaskOpacity(const RECT* destination, const RECT* source,
        void* destinationPlane, const void* sourcePlane, int sourceStride, int destinationStride,
        const void* sourcePalette, uint key, const uchar* mask, int maskStride, uint opacity);

    extern int colorCounts[FormatCount];
    extern uint bitsPerPixel[FormatCount];
    extern short* alphaBlendTable;
    extern Opaque* opaque[TableSize];
    extern Keyed* keyed[TableSize];
    extern Opacity* opacity[TableSize];
    extern Mask* mask[TableSize];
    extern MaskOpacity* maskOpacity[TableSize];
}
