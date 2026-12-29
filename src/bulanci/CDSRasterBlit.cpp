#include "CDSRasterBlit.h"
#include <stddef.h>
#include <string.h>

namespace CDSRasterBlit {
    // These callbacks reproduce the pixel results. Their VC8 code differs from the original.
    // Packed indices start at the high bits of each byte.
    template<Format F>
    struct Pixel {
        typedef char CheckPackedFormat[(F >= Indexed1 && F <= Indexed4) ? 1 : -1];
        enum { Bits = 1 << F, PerByte = 8 / Bits, Mask = (1 << Bits) - 1 };

        static uint Read(const uchar* row, int x) {
            const int shift = 8 - Bits - (x % PerByte) * Bits;
            return (row[x / PerByte] >> shift) & Mask;
        }
    };

    // Color planes use little-endian pixels and may begin at any byte boundary.
    template<int Width>
    struct DirectPixel {
        enum { Bytes = Width, Bits = Bytes * 8 };

        static uint Read(const uchar* row, int x) {
            const uchar* pixel = row + static_cast<ptrdiff_t>(x) * Bytes;
            uint value = 0;
            for (int i = 0; i < Bytes; ++i)
                value |= uint(pixel[i]) << (8 * i);
            return value;
        }

        static void Write(uchar* row, int x, uint value) {
            uchar* pixel = row + static_cast<ptrdiff_t>(x) * Bytes;
            for (int i = 0; i < Bytes; ++i)
                pixel[i] = static_cast<uchar>(value >> (8 * i));
        }
    };

    template<> struct Pixel<Indexed8> : DirectPixel<1> {};
    template<> struct Pixel<RGB565> : DirectPixel<2> {};
    template<> struct Pixel<BGR24> : DirectPixel<3> {};
    template<> struct Pixel<BGRA32> : DirectPixel<4> {};

    template<Format F>
    inline uint Decode(uint raw, const uint* palette) {
        if (F <= Indexed8)
            return palette[raw];
        if (F == RGB565)
            return ((raw & 0xf800) << 8) | ((raw & 0x7e0) << 5) | ((raw & 31) << 3);
        return raw;
    }

    template<Format F>
    inline uint Encode(uint rgb) {
        if (F == RGB565)
            return ((rgb >> 8) & 0xf800) | ((rgb >> 5) & 0x7e0) | ((rgb >> 3) & 31);
        return rgb;
    }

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

    enum Operation { Plain, WithKey, WithOpacity, WithMask, WithMaskOpacity };

    // Both rectangles are preclipped to the same size by the image dispatcher.
    template<Format S, Format D, Operation M>
    void Transfer(const RECT& dst, const RECT& src, void* destination, const void* source,
                  int sourceStride, int destinationStride, const void* palette, uint key,
                  const void* outputPalette, const uchar* maskPlane, int maskStride, uint opacity) {
        const uchar* in = static_cast<const uchar*>(source);
        uchar* out = static_cast<uchar*>(destination);
        const uint* sourcePalette = static_cast<const uint*>(palette);
        const uint* destinationPalette = static_cast<const uint*>(outputPalette);
        const int width = dst.right - dst.left;
        const int height = dst.bottom - dst.top;
        if (width <= 0 || height <= 0)
            return;

        const int fade = M == WithOpacity || M == WithMaskOpacity ? 255 - int(opacity & 255) : 0;
        for (int y = 0; y < height; ++y) {
            const ptrdiff_t sy = src.top + y;
            const uchar* input = in + sy * sourceStride;
            uchar* output = out + ptrdiff_t(dst.top + y) * destinationStride;
            if (M == Plain && S == D) {
                const ptrdiff_t bytes = Pixel<D>::Bytes;
                CopyRow(output + dst.left * bytes, input + src.left * bytes, width * bytes);
                continue;
            }

            for (int x = 0; x < width; ++x) {
                const int sx = src.left + x;
                const int dx = dst.left + x;
                const uint raw = Pixel<S>::Read(input, sx);
                if (M != Plain && raw == key)
                    continue;
                if (D == Indexed8) {
                    output[dx] = S <= Indexed8 ? static_cast<uchar>(raw)
                        : ExactIndex(Decode<S>(raw, 0), destinationPalette);
                    continue;
                }

                uint color = Decode<S>(raw, sourcePalette);
                if (M == WithOpacity || M == WithMask || M == WithMaskOpacity) {
                    const int mask = M == WithOpacity ? 255 : maskPlane[sy * maskStride + sx];
                    const uint background = Decode<D>(Pixel<D>::Read(output, dx), 0);
                    color = BlendColor(background, color, mask > fade ? mask - fade : 0);
                }
                if (M == Plain && S == Indexed4 && D == BGR24) {
                    // A fourth byte is written even at the end of the run.
                    Pixel<BGRA32>::Write(output + ptrdiff_t(dx) * 3, 0, color);
                } else {
                    Pixel<D>::Write(output, dx, Encode<D>(color));
                }
            }
        }
    }

    template<Format S, Format D>
    struct Blit {
        static void __cdecl Copy(const RECT* dst, const RECT* src, void* out, const void* in,
            int sourceStride, int destinationStride, const void* palette,
            const void* outputPalette) {
            Transfer<S, D, Plain>(*dst, *src, out, in, sourceStride, destinationStride,
                palette, 0, outputPalette, 0, 0, 255);
        }

        static void __cdecl CopyKeyed(const RECT* dst, const RECT* src, void* out, const void* in,
            int sourceStride, int destinationStride, const void* palette,
            uint key) {
            Transfer<S, D, WithKey>(*dst, *src, out, in, sourceStride, destinationStride,
                palette, key, 0, 0, 0, 255);
        }

        static void __cdecl Blend(const RECT* dst, const RECT* src, void* out, const void* in,
            int sourceStride, int destinationStride, const void* palette,
            uint key, uint opacity) {
            Transfer<S, D, WithOpacity>(*dst, *src, out, in, sourceStride, destinationStride,
                palette, key, 0, 0, 0, opacity);
        }

        static void __cdecl BlendMask(const RECT* dst, const RECT* src, void* out, const void* in,
            int sourceStride, int destinationStride, const void* palette,
            uint key, const uchar* mask, int maskStride) {
            Transfer<S, D, WithMask>(*dst, *src, out, in, sourceStride, destinationStride,
                palette, key, 0, mask, maskStride, 255);
        }

        static void __cdecl BlendMaskOpacity(const RECT* dst, const RECT* src, void* out, const void* in,
            int sourceStride, int destinationStride, const void* palette,
            uint key, const uchar* mask, int maskStride, uint opacity) {
            Transfer<S, D, WithMaskOpacity>(*dst, *src, out, in, sourceStride, destinationStride,
                palette, key, 0, mask, maskStride, opacity);
        }
    };

    Opaque* opaque[TableSize] = {
        0, 0, 0, Blit<Indexed1, Indexed8>::Copy, Blit<Indexed1, RGB565>::Copy,
        Blit<Indexed1, BGR24>::Copy, Blit<Indexed1, BGRA32>::Copy, 0,
        0, 0, 0, Blit<Indexed2, Indexed8>::Copy, Blit<Indexed2, RGB565>::Copy,
        Blit<Indexed2, BGR24>::Copy, Blit<Indexed2, BGRA32>::Copy, 0,
        0, 0, 0, Blit<Indexed4, Indexed8>::Copy, Blit<Indexed4, RGB565>::Copy,
        Blit<Indexed4, BGR24>::Copy, Blit<Indexed4, BGRA32>::Copy, 0,
        0, 0, 0, Blit<Indexed8, Indexed8>::Copy, Blit<Indexed8, RGB565>::Copy,
        Blit<Indexed8, BGR24>::Copy, Blit<Indexed8, BGRA32>::Copy, 0,
        0, 0, 0, Blit<RGB565, Indexed8>::Copy, Blit<RGB565, RGB565>::Copy,
        Blit<RGB565, BGR24>::Copy, Blit<RGB565, BGRA32>::Copy, 0,
        0, 0, 0, Blit<BGR24, Indexed8>::Copy, Blit<BGR24, RGB565>::Copy,
        Blit<BGR24, BGR24>::Copy, Blit<BGR24, BGRA32>::Copy, 0,
        0, 0, 0, Blit<BGRA32, Indexed8>::Copy, Blit<BGRA32, RGB565>::Copy,
        Blit<BGRA32, BGR24>::Copy, Blit<BGRA32, BGRA32>::Copy, 0,
        0, 0, 0, 0, 0, 0, 0, 0
    };

    Keyed* keyed[TableSize] = {
        0, 0, 0, 0, Blit<Indexed1, RGB565>::CopyKeyed,
        Blit<Indexed1, BGR24>::CopyKeyed, Blit<Indexed1, BGRA32>::CopyKeyed, 0,
        0, 0, 0, 0, Blit<Indexed2, RGB565>::CopyKeyed,
        Blit<Indexed2, BGR24>::CopyKeyed, Blit<Indexed2, BGRA32>::CopyKeyed, 0,
        0, 0, 0, 0, Blit<Indexed4, RGB565>::CopyKeyed,
        Blit<Indexed4, BGR24>::CopyKeyed, Blit<Indexed4, BGRA32>::CopyKeyed, 0,
        0, 0, 0, 0, Blit<Indexed8, RGB565>::CopyKeyed,
        Blit<Indexed8, BGR24>::CopyKeyed, Blit<Indexed8, BGRA32>::CopyKeyed, 0,
        0, 0, 0, 0, Blit<RGB565, RGB565>::CopyKeyed,
        Blit<RGB565, BGR24>::CopyKeyed, Blit<RGB565, BGRA32>::CopyKeyed, 0,
        0, 0, 0, 0, Blit<BGR24, RGB565>::CopyKeyed,
        Blit<BGR24, BGR24>::CopyKeyed, Blit<BGR24, BGRA32>::CopyKeyed, 0,
        0, 0, 0, 0, Blit<BGRA32, RGB565>::CopyKeyed,
        Blit<BGRA32, BGR24>::CopyKeyed, Blit<BGRA32, BGRA32>::CopyKeyed, 0,
        0, 0, 0, 0, 0, 0, 0, 0
    };

    Opacity* opacity[TableSize] = {
        0, 0, 0, 0, Blit<Indexed1, RGB565>::Blend,
        Blit<Indexed1, BGR24>::Blend, Blit<Indexed1, BGRA32>::Blend, 0,
        0, 0, 0, 0, Blit<Indexed2, RGB565>::Blend,
        Blit<Indexed2, BGR24>::Blend, Blit<Indexed2, BGRA32>::Blend, 0,
        0, 0, 0, 0, Blit<Indexed4, RGB565>::Blend,
        Blit<Indexed4, BGR24>::Blend, Blit<Indexed4, BGRA32>::Blend, 0,
        0, 0, 0, 0, Blit<Indexed8, RGB565>::Blend,
        Blit<Indexed8, BGR24>::Blend, Blit<Indexed8, BGRA32>::Blend, 0,
        0, 0, 0, 0, Blit<RGB565, RGB565>::Blend,
        Blit<RGB565, BGR24>::Blend, Blit<RGB565, BGRA32>::Blend, 0,
        0, 0, 0, 0, Blit<BGR24, RGB565>::Blend,
        Blit<BGR24, BGR24>::Blend, Blit<BGR24, BGRA32>::Blend, 0,
        0, 0, 0, 0, Blit<BGRA32, RGB565>::Blend,
        Blit<BGRA32, BGR24>::Blend, Blit<BGRA32, BGRA32>::Blend, 0,
        0, 0, 0, 0, 0, 0, 0, 0
    };

    Mask* mask[TableSize] = {
        0, 0, 0, 0, Blit<Indexed1, RGB565>::BlendMask,
        Blit<Indexed1, BGR24>::BlendMask, Blit<Indexed1, BGRA32>::BlendMask, 0,
        0, 0, 0, 0, Blit<Indexed2, RGB565>::BlendMask,
        Blit<Indexed2, BGR24>::BlendMask, Blit<Indexed2, BGRA32>::BlendMask, 0,
        0, 0, 0, 0, Blit<Indexed4, RGB565>::BlendMask,
        Blit<Indexed4, BGR24>::BlendMask, Blit<Indexed4, BGRA32>::BlendMask, 0,
        0, 0, 0, 0, Blit<Indexed8, RGB565>::BlendMask,
        Blit<Indexed8, BGR24>::BlendMask, Blit<Indexed8, BGRA32>::BlendMask, 0,
        0, 0, 0, 0, Blit<RGB565, RGB565>::BlendMask,
        Blit<RGB565, BGR24>::BlendMask, Blit<RGB565, BGRA32>::BlendMask, 0,
        0, 0, 0, 0, Blit<BGR24, RGB565>::BlendMask,
        Blit<BGR24, BGR24>::BlendMask, Blit<BGR24, BGRA32>::BlendMask, 0,
        0, 0, 0, 0, Blit<BGRA32, RGB565>::BlendMask,
        Blit<BGRA32, BGR24>::BlendMask, Blit<BGRA32, BGRA32>::BlendMask, 0,
        0, 0, 0, 0, 0, 0, 0, 0
    };

    MaskOpacity* maskOpacity[TableSize] = {
        0, 0, 0, 0, Blit<Indexed1, RGB565>::BlendMaskOpacity,
        Blit<Indexed1, BGR24>::BlendMaskOpacity, Blit<Indexed1, BGRA32>::BlendMaskOpacity, 0,
        0, 0, 0, 0, Blit<Indexed2, RGB565>::BlendMaskOpacity,
        Blit<Indexed2, BGR24>::BlendMaskOpacity, Blit<Indexed2, BGRA32>::BlendMaskOpacity, 0,
        0, 0, 0, 0, Blit<Indexed4, RGB565>::BlendMaskOpacity,
        Blit<Indexed4, BGR24>::BlendMaskOpacity, Blit<Indexed4, BGRA32>::BlendMaskOpacity, 0,
        0, 0, 0, 0, Blit<Indexed8, RGB565>::BlendMaskOpacity,
        Blit<Indexed8, BGR24>::BlendMaskOpacity, Blit<Indexed8, BGRA32>::BlendMaskOpacity, 0,
        0, 0, 0, 0, Blit<RGB565, RGB565>::BlendMaskOpacity,
        Blit<RGB565, BGR24>::BlendMaskOpacity, Blit<RGB565, BGRA32>::BlendMaskOpacity, 0,
        0, 0, 0, 0, Blit<BGR24, RGB565>::BlendMaskOpacity,
        Blit<BGR24, BGR24>::BlendMaskOpacity, Blit<BGR24, BGRA32>::BlendMaskOpacity, 0,
        0, 0, 0, 0, Blit<BGRA32, RGB565>::BlendMaskOpacity,
        Blit<BGRA32, BGR24>::BlendMaskOpacity, Blit<BGRA32, BGRA32>::BlendMaskOpacity, 0,
        0, 0, 0, 0, 0, 0, 0, 0
    };
}
