#ifndef BULANCI_TEST_RASTER_H
#define BULANCI_TEST_RASTER_H

// Standalone behavioral reference for the original 32-bit raster callbacks.
#include "Pixel.h"
#include <string.h>

namespace Raster {

enum Mode { Opaque, Keyed, Opacity, Mask, MaskOpacity };

struct Job {
    Rect destination, source;
    uchar* out;
    const uchar* in;
    int sourceStride, destinationStride;
    const uint* sourcePalette;
    const uint* destinationPalette;
    uint key;
    const uchar* mask;
    int maskStride;
    uint opacity;
};

inline uchar ExactIndex(uint color, const uint* palette) {
    for (int i = 0; i < 256; ++i)
        if (palette[i] == (color & 0xffffff))
            return static_cast<uchar>(i);
    return 0;
}

inline uint BlendColor(uint background, uint foreground, int coverage) {
    // The blend table truncates signed deltas toward zero. Alpha is copied.
    uint result = foreground & 0xff000000u;
    for (int shift = 0; shift < 24; shift += 8) {
        const int from = (background >> shift) & 255;
        const int to = (foreground >> shift) & 255;
        const int delta = (to - from) * coverage;
        const int change = delta < 0 ? -((-delta) / 255) : delta / 255;
        result |= uint(from + change) << shift;
    }
    return result;
}

// Each four-byte read precedes its write, even on overlapping surfaces.
inline void CopyRow(uchar* out, const uchar* in, ptrdiff_t bytes) {
    ptrdiff_t i = 0;
    for (; i <= bytes - 4; i += 4) {
        uchar word[4];
        memcpy(word, in + i, 4);
        memcpy(out + i, word, 4);
    }
    for (; i < bytes; ++i)
        out[i] = in[i];
}

// Both rectangles are preclipped to the same size by the image dispatcher.
template<Format S, Format D, Mode M>
void Blit(const Job& job) {
    const Rect& dst = job.destination;
    const Rect& src = job.source;
    const int width = dst.right - dst.left;
    const int height = dst.bottom - dst.top;
    if (width <= 0 || height <= 0)
        return;

    const int fade = M == Opacity || M == MaskOpacity ? 255 - int(job.opacity & 255) : 0;
    for (int y = 0; y < height; ++y) {
        const ptrdiff_t sy = src.top + y;
        const uchar* input = job.in + sy * job.sourceStride;
        uchar* output = job.out + ptrdiff_t(dst.top + y) * job.destinationStride;
        if (M == Opaque && S == D) {
            const ptrdiff_t bytes = Pixel<D>::Bytes;
            CopyRow(output + dst.left * bytes, input + src.left * bytes, width * bytes);
            continue;
        }

        for (int x = 0; x < width; ++x) {
            const int sx = src.left + x;
            const int dx = dst.left + x;
            const uint raw = Pixel<S>::Read(input, sx);
            if (M != Opaque && raw == job.key)
                continue;
            if (D == Indexed8) {
                output[dx] = S <= Indexed8 ? static_cast<uchar>(raw)
                    : ExactIndex(Decode<S>(raw, 0), job.destinationPalette);
                continue;
            }

            uint color = Decode<S>(raw, job.sourcePalette);
            if (M == Opacity || M == Mask || M == MaskOpacity) {
                const int mask = M == Opacity ? 255 : job.mask[sy * job.maskStride + sx];
                const uint background = Decode<D>(Pixel<D>::Read(output, dx), 0);
                color = BlendColor(background, color, mask > fade ? mask - fade : 0);
            }
            if (M == Opaque && S == Indexed4 && D == BGR24) {
                // A fourth byte is written even at the end of the run.
                Pixel<BGRA32>::Write(output + ptrdiff_t(dx) * 3, 0, color);
            } else {
                Pixel<D>::Write(output, dx, Encode<D>(color));
            }
        }
    }
}

typedef void (*Kernel)(const Job&);

template<Mode M>
Kernel Lookup(unsigned slot) {
    static const Kernel table[7][4] = {
        {Blit<Indexed1, Indexed8, M>, Blit<Indexed1, RGB565, M>,
         Blit<Indexed1, BGR24, M>, Blit<Indexed1, BGRA32, M>},
        {Blit<Indexed2, Indexed8, M>, Blit<Indexed2, RGB565, M>,
         Blit<Indexed2, BGR24, M>, Blit<Indexed2, BGRA32, M>},
        {Blit<Indexed4, Indexed8, M>, Blit<Indexed4, RGB565, M>,
         Blit<Indexed4, BGR24, M>, Blit<Indexed4, BGRA32, M>},
        {Blit<Indexed8, Indexed8, M>, Blit<Indexed8, RGB565, M>,
         Blit<Indexed8, BGR24, M>, Blit<Indexed8, BGRA32, M>},
        {Blit<RGB565, Indexed8, M>, Blit<RGB565, RGB565, M>,
         Blit<RGB565, BGR24, M>, Blit<RGB565, BGRA32, M>},
        {Blit<BGR24, Indexed8, M>, Blit<BGR24, RGB565, M>,
         Blit<BGR24, BGR24, M>, Blit<BGR24, BGRA32, M>},
        {Blit<BGRA32, Indexed8, M>, Blit<BGRA32, RGB565, M>,
         Blit<BGRA32, BGR24, M>, Blit<BGRA32, BGRA32, M>}
    };
    const unsigned src = slot / 8;
    const unsigned dst = slot % 8;
    if (src >= 7 || dst < (M == Opaque ? 3u : 4u) || dst > 6)
        return 0;
    return table[src][dst - 3];
}

inline Kernel Lookup(unsigned mode, unsigned slot) {
    switch (mode) {
    case Opaque: return Lookup<Opaque>(slot);
    case Keyed: return Lookup<Keyed>(slot);
    case Opacity: return Lookup<Opacity>(slot);
    case Mask: return Lookup<Mask>(slot);
    case MaskOpacity: return Lookup<MaskOpacity>(slot);
    default: return 0;
    }
}

} // namespace Raster
#endif
