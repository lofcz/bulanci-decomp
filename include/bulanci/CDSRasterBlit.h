#pragma once

#include <globals.h>
#include <limits.h>

namespace CDSRasterBlit {
    enum Format {
        Indexed1, Indexed2, Indexed4, Indexed8, RGB565, BGR24, BGRA32,
        InvalidFormat, FormatCount
    };
    enum {
        TableSize = FormatCount * FormatCount,
        MaxIndexBits = 8,
        MaxPaletteEntries = 1 << MaxIndexBits,
        RgbMask = 0x00ffffff,
        FullOpacity = RgbMask
    };
    enum {
        ChannelLevels = UCHAR_MAX + 1,
        BlendEntryShift = 1,
        BlendRowShift = CHAR_BIT + BlendEntryShift
    };
    enum {
        RedMask565 = 0xf800, GreenMask565 = 0x07e0, BlueMask565 = 0x001f,
        GreenBlueMask565 = GreenMask565 | BlueMask565,
        RedShift565 = 8, GreenShift565 = 5, BlueShift565 = 3
    };

    inline int TableIndex(Format sourceFormat, Format destinationFormat) {
        return sourceFormat * FormatCount + destinationFormat;
    }

    inline uint UnpackRGB565(uint pixel) {
        return ((pixel & RedMask565) << RedShift565) | ((pixel & GreenMask565) << GreenShift565) |
               ((pixel & BlueMask565) << BlueShift565);
    }

    inline uint PackRGB565(uint color) {
        return ((color >> RedShift565) & RedMask565) | ((color >> GreenShift565) & GreenMask565) |
               ((color >> BlueShift565) & BlueMask565);
    }

    typedef void __cdecl Opaque(
        const RECT* destination, const RECT* source, void* destinationPlane, const void* sourcePlane,
        int sourceStride, int destinationStride, const void* sourcePalette, const void* destinationPalette);

    typedef void __cdecl Keyed(
        const RECT* destination, const RECT* source, void* destinationPlane, const void* sourcePlane,
        int sourceStride, int destinationStride, const void* sourcePalette, uint key);

    typedef void __cdecl Opacity(
        const RECT* destination, const RECT* source, void* destinationPlane, const void* sourcePlane,
        int sourceStride, int destinationStride, const void* sourcePalette, uint key, uint opacity);

    typedef void __cdecl Mask(const RECT* destination, const RECT* source, void* destinationPlane,
                              const void* sourcePlane, int sourceStride, int destinationStride,
                              const void* sourcePalette, uint key, const uchar* mask, int maskStride);

    typedef void __cdecl MaskOpacity(
        const RECT* destination, const RECT* source, void* destinationPlane, const void* sourcePlane,
        int sourceStride, int destinationStride, const void* sourcePalette, uint key, const uchar* mask,
        int maskStride, uint opacity);

    extern int colorCounts[FormatCount];
    extern uint bitsPerPixel[FormatCount];
    extern short* alphaBlendTable;
    extern Opaque* opaque[TableSize];
    extern Keyed* keyed[TableSize];
    extern Opacity* opacity[TableSize];
    extern Mask* mask[TableSize];
    extern MaskOpacity* maskOpacity[TableSize];
}
