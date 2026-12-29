#ifndef BULANCI_CDS_RASTER_BLIT_H
#define BULANCI_CDS_RASTER_BLIT_H

#include <globals.h>

namespace CDSRasterBlit {
    enum Format { Indexed1, Indexed2, Indexed4, Indexed8, RGB565, BGR24, BGRA32, Unknown, FormatCount };
    enum { TableSize = FormatCount * FormatCount };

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

    // Indexed by source format * FormatCount + destination format.
    extern Opaque* opaque[TableSize];
    extern Keyed* keyed[TableSize];
    extern Opacity* opacity[TableSize];
    extern Mask* mask[TableSize];
    extern MaskOpacity* maskOpacity[TableSize];
}

#endif
