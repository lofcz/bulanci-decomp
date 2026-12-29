#include "CDSRasterBlit.h"
#include <stddef.h>
#include <string.h>

namespace CDSRasterBlit {
    // Portable implementations also define the generic Blit interface.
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

#if defined(_MSC_VER) && defined(_M_IX86)
    // The dispatcher supplies clipped nonempty rectangles. ESI and EDI
    // walk the source and destination, EDX the optional mask. Packed
    // sources keep the current bit offset in CL. VC8 owns the frame.
    //
    // State shared by the row and pixel loops. A mask advances in bytes
    // independently of the source and destination color formats.
    struct RowState {
        int sourceSkip;
        int remaining;
        int rows;
        int destSkip;
        int firstShift;
        int rowBytes;
    };

    // Each scanline counts destination bytes. The skips below advance the
    // cursors from the end of one clipped span to the next start. With a
    // packed source the last pixel can leave ESI inside the same byte.
#define WIDTH(rect)                                           \
    __asm { mov ebx, rect }                                   \
    __asm { mov eax, [ebx]RECT.right }                        \
    __asm { sub eax, [ebx]RECT.left }

#define PACKED_SKIP(shift)                                    \
    __asm { mov ebx, src }                                    \
    __asm { mov edx, [ebx]RECT.right }                        \
    __asm { shr edx, shift }                                  \
    __asm { mov eax, [ebx]RECT.left }                         \
    __asm { shr eax, shift }                                  \
    __asm { mov ebx, sourceStride }                           \
    __asm { sub edx, eax }                                    \
    __asm { sub ebx, edx }

#define SKIP_Indexed1(rect, stride) PACKED_SKIP(3)
#define SKIP_Indexed2(rect, stride) PACKED_SKIP(2)
#define SKIP_Indexed4(rect, stride) PACKED_SKIP(1)
#define SKIP_Indexed8(rect, stride)                           \
    WIDTH(rect)                                               \
    __asm { mov ebx, stride }                                 \
    __asm { sub ebx, eax }
#define SKIP_RGB565(rect, stride)                             \
    WIDTH(rect)                                               \
    __asm { mov ebx, stride }                                 \
    __asm { add eax, eax }                                    \
    __asm { sub ebx, eax }
#define SKIP_BGR24(rect, stride)                              \
    WIDTH(rect)                                               \
    __asm { mov ebx, stride }                                 \
    __asm { sub ebx, eax }                                    \
    __asm { sub ebx, eax }                                    \
    __asm { sub ebx, eax }
#define SKIP_BGRA32(rect, stride)                             \
    WIDTH(rect)                                               \
    __asm { mov ebx, stride }                                 \
    __asm { shl eax, 2 }                                      \
    __asm { sub ebx, eax }

#define SCALE_Indexed8
#define SCALE_RGB565 __asm { shl eax, 1 }
#define SCALE_BGR24                                           \
    __asm { mov ecx, eax }                                    \
    __asm { add eax, ecx }                                    \
    __asm { add eax, ecx }
#define SCALE_BGRA32 __asm { shl eax, 2 }

#define SPAN(S, D)                                            \
    SKIP_##S(src, sourceStride)                               \
    __asm { mov span.sourceSkip, ebx }                        \
    SKIP_##D(dst, destinationStride)                          \
    __asm { mov span.destSkip, ebx }                          \
    WIDTH(dst)                                                \
    SCALE_##D                                                 \
    __asm { mov span.rowBytes, eax }                          \
    __asm { mov eax, [ebx]RECT.bottom }                       \
    __asm { sub eax, [ebx]RECT.top }                          \
    __asm { mov span.rows, eax }

    // Compute the first pixel of a plane from its own stride. EDX is the
    // high half of each product, so the mask cursor is saved until last.
#define TOP(rect, cursor, plane, pitch)                       \
    __asm { mov ebx, rect }                                   \
    __asm { mov cursor, plane }                               \
    __asm { mov eax, [ebx]RECT.top }                          \
    __asm { imul pitch }

#define LEFT_Indexed8 __asm { add eax, [ebx]RECT.left }
#define LEFT_RGB565 LEFT_Indexed8 LEFT_Indexed8
#define LEFT_BGR24 LEFT_RGB565 LEFT_Indexed8
#define LEFT_BGRA32                                           \
    __asm { mov ecx, [ebx]RECT.left }                         \
    __asm { shl ecx, 2 }                                      \
    __asm { add eax, ecx }

#define START_MASK                                            \
    SKIP_Indexed8(src, maskStride)                            \
    __asm { mov maskSkip, ebx }                               \
    TOP(src, edi, mask, maskStride)                           \
    LEFT_Indexed8                                             \
    __asm { add edi, eax }                                    \
    __asm { push edi }

#define START_PACKED(shift, indexMask)                        \
    __asm { add esi, eax }                                    \
    __asm { mov edx, [ebx]RECT.left }                         \
    __asm { mov eax, edx }                                    \
    __asm { and eax, indexMask }                              \
    __asm { shr edx, shift }                                  \
    __asm { add esi, edx }                                    \
    __asm { mov ecx, indexMask }                              \
    __asm { sub ecx, eax }

#define START_Indexed1 START_PACKED(3, 7)
#define START_Indexed2 START_PACKED(2, 3) __asm { shl ecx, 1 }
#define START_Indexed4 START_PACKED(1, 1) __asm { shl ecx, 2 }
#define START_Indexed8 LEFT_Indexed8 __asm { add esi, eax }
#define START_RGB565 LEFT_RGB565 __asm { add esi, eax }
#define START_BGR24 LEFT_BGR24 __asm { add esi, eax }
#define START_BGRA32 LEFT_BGRA32 __asm { add esi, eax }

#define SET_OPACITY                                           \
    __asm { mov eax, opacity }                                \
    __asm { and eax, 0xff }                                   \
    __asm { mov opacity, eax }

#define PLANES(S, D)                                          \
    TOP(dst, edi, destPlane, destinationStride)               \
    LEFT_##D                                                  \
    __asm { add edi, eax }                                    \
    TOP(src, esi, sourcePlane, sourceStride)                  \
    START_##S                                                 \
    __asm { mov span.firstShift, ecx }

#define ROW_START                                             \
    __asm { nextRow: }                                        \
    __asm { mov ecx, span.firstShift }                        \
    __asm { mov eax, span.rowBytes }                          \
    __asm { mov span.remaining, eax }

#define ADVANCE_PACKED(bits, restart)                         \
    __asm { sub ecx, bits }                                   \
    __asm { jge sameByte }                                    \
    __asm { inc esi }                                         \
    __asm { mov ecx, restart }                                \
    __asm { sameByte: }

#define ADVANCE_Indexed1 ADVANCE_PACKED(1, 7)
#define ADVANCE_Indexed2 ADVANCE_PACKED(2, 6)
#define ADVANCE_Indexed4 ADVANCE_PACKED(4, 4)
#define ADVANCE_Indexed8 __asm { inc esi }
#define ADVANCE_RGB565 __asm { add esi, 2 }
#define ADVANCE_BGR24 __asm { add esi, 3 }
#define ADVANCE_BGRA32 __asm { add esi, 4 }

#define BYTES_Indexed8 1
#define BYTES_RGB565 2
#define BYTES_BGR24 3
#define BYTES_BGRA32 4
#define NEXT_PIXEL(S, D)                                      \
    ADVANCE_##S                                               \
    __asm { add edi, BYTES_##D }                              \
    __asm { sub span.remaining, BYTES_##D }                   \
    __asm { jne nextPixel }

#define ADVANCE_PLANES                                        \
    __asm { add esi, span.sourceSkip }                        \
    __asm { add edi, span.destSkip }

#define ROW_END                                               \
    __asm { dec span.rows }                                   \
    __asm { jne nextRow }

    // Plain equal-format spans are copied as whole rows.
#define COPY_ROW                                              \
    __asm { mov ecx, span.remaining }                         \
    __asm { mov eax, ecx }                                    \
    __asm { shr ecx, 2 }                                      \
    __asm { and eax, 3 }                                      \
    __asm { rep movsd }                                       \
    __asm { mov ecx, eax }                                    \
    __asm { rep movsb }

    // Expand 5:6:5 to 8:8:8 with zero low bits. After shifting the low
    // eleven bits by three, the green field occupies the high byte.
#define EXPAND_RGB565(full, half, high)                       \
    __asm { mov [esp - 4], full }                             \
    __asm { and full, 0xf800 }                                \
    __asm { shl full, 8 }                                     \
    __asm { mov [esp - 8], full }                             \
    __asm { mov full, [esp - 4] }                             \
    __asm { and full, 0x7ff }                                 \
    __asm { shl half, 3 }                                     \
    __asm { shl high, 2 }                                     \
    __asm { or full, [esp - 8] }

    // Load the red byte separately so the read ends at this pixel.
#define READ_BGR24(full, half, low, cursor)                   \
    __asm { xor full, full }                                  \
    __asm { mov low, [cursor + 2] }                           \
    __asm { shl full, 16 }                                    \
    __asm { mov half, [cursor] }

    // Keep the source in EAX while decoding the background into EBX.
#define READ_BACKGROUND_RGB565                                \
    __asm { xor ebx, ebx }                                    \
    __asm { mov bx, [edi] }                                   \
    EXPAND_RGB565(ebx, bx, bh)

#define READ_BACKGROUND_BGR24 READ_BGR24(ebx, bx, bl, edi)
#define READ_BACKGROUND_BGRA32                                \
    __asm { mov ebx, [edi] }

    // CDSApp::InitAlphaBlendLut stores 256 signed words per delta.
    // Save the selected coverage column just below the two stacked pixels.
#define BLEND_COLUMN                                          \
    __asm { shl eax, 1 }                                      \
    __asm { add eax, DAT_004b84f8 }                           \
    __asm { mov [esp - 4], eax }

    // Add the scaled difference to the background at [esp], replacing
    // only the source B, G and R bytes at [esp + 4]. Alpha stays intact.
#define BLEND_CHANNEL(channel)                                \
    __asm { xor eax, eax }                                    \
    __asm { xor ebx, ebx }                                    \
    __asm { mov bl, [esp + channel] }                         \
    __asm { mov al, [esp + 4 + channel] }                     \
    __asm { sub eax, ebx }                                    \
    __asm { add eax, 255 }                                    \
    __asm { shl eax, 9 }                                      \
    __asm { add eax, [esp - 4] }                              \
    __asm { add bx, [eax] }                                   \
    __asm { mov [esp + 4 + channel], bl }

    // The constant-opacity path selects its column for each channel.
#define BLEND_WITH_OPACITY(channel)                           \
    __asm { mov eax, opacity }                                \
    BLEND_COLUMN                                              \
    BLEND_CHANNEL(channel)

#define BLEND_Blend                                           \
    __asm { push eax }                                        \
    __asm { push ebx }                                        \
    BLEND_WITH_OPACITY(0)                                     \
    BLEND_WITH_OPACITY(1)                                     \
    BLEND_WITH_OPACITY(2)                                     \
    __asm { pop ebx }                                         \
    __asm { pop eax }

    // Both mask paths share a single coverage value across the pixel.
#define LOAD_BLEND_MASK                                       \
    __asm { push eax }                                        \
    __asm { push ebx }                                        \
    __asm { xor eax, eax }                                    \
    __asm { mov al, [edx] }

#define BLEND_MASKED_PIXEL                                    \
    BLEND_COLUMN                                              \
    BLEND_CHANNEL(0)                                          \
    BLEND_CHANNEL(1)                                          \
    BLEND_CHANNEL(2)                                          \
    __asm { pop ebx }                                         \
    __asm { pop eax }

#define BLEND_BlendMask                                       \
    LOAD_BLEND_MASK                                           \
    BLEND_MASKED_PIXEL

    // Reducing opacity subtracts a constant fade from the mask.
#define BLEND_BlendMaskOpacity                                \
    LOAD_BLEND_MASK                                           \
    __asm { add eax, opacity }                                \
    __asm { sub eax, 255 }                                    \
    __asm { jge coverageReady }                               \
    __asm { xor eax, eax }                                    \
    __asm { coverageReady: }                                  \
    BLEND_MASKED_PIXEL

    // Compare the raw source value before palette lookup or RGB565 expansion.
    // For packed sources CL selects the pixel, starting at the high bits.
#define LOAD_PACKED(indexMask)                                \
    __asm { mov al, [esi] }                                   \
    __asm { shr al, cl }                                      \
    __asm { and eax, indexMask }

#define LOAD_Indexed1 LOAD_PACKED(1)
#define LOAD_Indexed2 LOAD_PACKED(3)
#define LOAD_Indexed4 LOAD_PACKED(15)
#define LOAD_Indexed8                                         \
    __asm { xor eax, eax }                                    \
    __asm { mov al, [esi] }

    // A keyed 565-to-565 copy clears the high word just once per row.
#define LOAD_RGB565_KEYED __asm { mov ax, [esi] }
#define LOAD_RGB565                                           \
    __asm { xor eax, eax }                                    \
    LOAD_RGB565_KEYED
#define LOAD_BGR24 READ_BGR24(eax, ax, al, esi)
#define LOAD_BGRA32 __asm { mov eax, [esi] }

#define TEST_KEY                                              \
    __asm { cmp eax, key }                                    \
    __asm { je skipPixel }

    // Some keyed copies keep the palette in EBX for the whole row.
#define DECODE_CACHED __asm { mov eax, [ebx + eax * 4] }
#define DECODE_INDEX                                          \
    __asm { shl eax, 2 }                                      \
    __asm { add eax, palette }                                \
    __asm { mov eax, [eax] }

#define DECODE_Indexed1 DECODE_INDEX
#define DECODE_Indexed2 DECODE_INDEX
#define DECODE_Indexed4 DECODE_INDEX
#define DECODE_Indexed8 DECODE_INDEX
#define DECODE_RGB565 EXPAND_RGB565(eax, ax, ah)
#define DECODE_BGR24
#define DECODE_BGRA32

    // Direct color to Indexed8 uses the first exact RGB match or index zero.
#define FIND_INDEX                                            \
    __asm { and eax, 0xffffff }                               \
    __asm { mov ebx, outputPalette }                          \
    __asm { xor edx, edx }                                    \
    __asm { scanPalette: }                                    \
    __asm { cmp eax, [ebx + edx * 4] }                        \
    __asm { je indexReady }                                   \
    __asm { inc edx }                                         \
    __asm { cmp edx, 256 }                                    \
    __asm { jne scanPalette }                                 \
    __asm { xor edx, edx }                                    \
    __asm { indexReady: }                                     \
    __asm { mov eax, edx }

    // Quantize only RGB for a 16-bit target. A 24-bit target writes a
    // word and a byte, except for the original Indexed4 copy below.
#define STORE_Indexed8 __asm { mov [edi], al }
#define STORE_RGB565                                          \
    __asm { shr ah, 2 }                                       \
    __asm { shr eax, 3 }                                      \
    __asm { mov [esp - 4], eax }                              \
    __asm { shr eax, 5 }                                      \
    __asm { and eax, 0xf800 }                                 \
    __asm { mov [esp - 8], eax }                              \
    __asm { mov eax, [esp - 4] }                              \
    __asm { and eax, 0x7ff }                                  \
    __asm { or eax, [esp - 8] }                               \
    __asm { mov [edi], ax }
#define STORE_BGR24                                           \
    __asm { mov [edi], ax }                                   \
    __asm { shr eax, 16 }                                     \
    __asm { mov [edi + 2], al }
#define STORE_BGRA32 __asm { mov [edi], eax }

#define RASTER_ARGS                                           \
    const RECT* dst, const RECT* src, void* destPlane,        \
    const void* sourcePlane, int sourceStride,                \
    int destinationStride, const void* palette
#define ARGS_Copy RASTER_ARGS, const void* outputPalette
#define ARGS_CopyKeyed RASTER_ARGS, uint key
#define ARGS_Blend ARGS_CopyKeyed, uint opacity
#define ARGS_BlendMask ARGS_CopyKeyed, const uchar* mask, int maskStride
#define ARGS_BlendMaskOpacity ARGS_BlendMask, uint opacity

#define RASTER_START(S, D)                                    \
    SPAN(S, D)                                                \
    PLANES(S, D)                                              \
    ROW_START
#define RASTER_END ADVANCE_PLANES ROW_END

    // A copy may transfer packed indices directly, expand through the
    // palette, or search for the result in the destination palette.
#define COPY_INDEX(S, D)                                      \
    __asm { nextPixel: }                                      \
    LOAD_##S                                                  \
    STORE_Indexed8                                            \
    NEXT_PIXEL(S, D)
#define COPY_QUANTIZED(S, D)                                  \
    __asm { nextPixel: }                                      \
    LOAD_##S                                                  \
    DECODE_##S                                                \
    FIND_INDEX                                                \
    STORE_Indexed8                                            \
    NEXT_PIXEL(S, D)
#define COPY_COLOR(S, D)                                      \
    __asm { nextPixel: }                                      \
    LOAD_##S                                                  \
    DECODE_##S                                                \
    STORE_##D                                                 \
    NEXT_PIXEL(S, D)
    // The original Indexed4 to BGR24 path writes a DWORD and advances
    // by three bytes, even at the last pixel.
#define COPY_WIDE(S, D)                                       \
    __asm { nextPixel: }                                      \
    LOAD_##S                                                  \
    DECODE_##S                                                \
    STORE_BGRA32                                              \
    NEXT_PIXEL(S, D)
#define COPY_IDENTICAL(S, D) COPY_ROW

#define KEY_COLOR(S, D)                                       \
    __asm { nextPixel: }                                      \
    LOAD_##S                                                  \
    TEST_KEY                                                  \
    DECODE_##S                                                \
    STORE_##D                                                 \
    __asm { skipPixel: }                                      \
    NEXT_PIXEL(S, D)
#define KEY_PALETTE(S, D)                                     \
    __asm { mov ebx, palette }                                \
    __asm { nextPixel: }                                      \
    LOAD_##S                                                  \
    TEST_KEY                                                  \
    DECODE_CACHED                                             \
    STORE_##D                                                 \
    __asm { skipPixel: }                                      \
    NEXT_PIXEL(S, D)
#define KEY_RGB565(S, D)                                      \
    __asm { xor eax, eax }                                    \
    __asm { nextPixel: }                                      \
    LOAD_RGB565_KEYED                                         \
    TEST_KEY                                                  \
    __asm { mov [edi], ax }                                   \
    __asm { skipPixel: }                                      \
    NEXT_PIXEL(S, D)

#define COPY_KERNEL(method, S, D, pixels)                     \
    template<> void Blit<S, D>::method(ARGS_##method) {       \
        RowState span;                                        \
        RASTER_START(S, D)                                    \
        pixels(S, D)                                          \
        RASTER_END                                            \
    }

#define BLEND_PIXEL(method, S, D)                             \
    __asm { nextPixel: }                                      \
    LOAD_##S                                                  \
    TEST_KEY                                                  \
    READ_BACKGROUND_##D                                       \
    DECODE_##S                                                \
    BLEND_##method                                            \
    STORE_##D                                                 \
    __asm { skipPixel: }

#define OPACITY_KERNEL(S, D)                                  \
    template<> void Blit<S, D>::Blend(ARGS_Blend) {           \
        RowState span;                                        \
        SET_OPACITY                                           \
        RASTER_START(S, D)                                    \
        BLEND_PIXEL(Blend, S, D)                              \
        NEXT_PIXEL(S, D)                                      \
        RASTER_END                                            \
    }

#define OPACITY_BlendMask
#define OPACITY_BlendMaskOpacity SET_OPACITY
#define MASK_KERNEL(method, S, D)                             \
    template<> void Blit<S, D>::method(ARGS_##method) {       \
        int maskSkip;                                         \
        RowState span;                                        \
        OPACITY_##method                                      \
        SPAN(S, D)                                            \
        START_MASK                                            \
        PLANES(S, D)                                          \
        __asm { pop edx }                                     \
        ROW_START                                             \
        BLEND_PIXEL(method, S, D)                             \
        __asm { inc edx }                                     \
        NEXT_PIXEL(S, D)                                      \
        ADVANCE_PLANES                                        \
        __asm { add edx, maskSkip }                           \
        ROW_END                                               \
    }

// !FUNC 0x0043ce50 BEGIN
    COPY_KERNEL(Copy, Indexed1, Indexed8, COPY_INDEX)
// !FUNC 0x0043ce50 END

// !FUNC 0x0043cf10 BEGIN
    COPY_KERNEL(Copy, Indexed1, RGB565, COPY_COLOR)
// !FUNC 0x0043cf10 END

// !FUNC 0x0043d000 BEGIN
    COPY_KERNEL(Copy, Indexed1, BGR24, COPY_COLOR)
// !FUNC 0x0043d000 END

// !FUNC 0x0043d0d0 BEGIN
    COPY_KERNEL(Copy, Indexed1, BGRA32, COPY_COLOR)
// !FUNC 0x0043d0d0 END

// !FUNC 0x0043d1a0 BEGIN
    COPY_KERNEL(Copy, Indexed2, Indexed8, COPY_INDEX)
// !FUNC 0x0043d1a0 END

// !FUNC 0x0043d260 BEGIN
    COPY_KERNEL(Copy, Indexed2, RGB565, COPY_COLOR)
// !FUNC 0x0043d260 END

// !FUNC 0x0043d350 BEGIN
    COPY_KERNEL(Copy, Indexed2, BGR24, COPY_COLOR)
// !FUNC 0x0043d350 END

// !FUNC 0x0043d420 BEGIN
    COPY_KERNEL(Copy, Indexed2, BGRA32, COPY_COLOR)
// !FUNC 0x0043d420 END

// !FUNC 0x0043d4f0 BEGIN
    COPY_KERNEL(Copy, Indexed4, Indexed8, COPY_INDEX)
// !FUNC 0x0043d4f0 END

// !FUNC 0x0043d5b0 BEGIN
    COPY_KERNEL(Copy, Indexed4, RGB565, COPY_COLOR)
// !FUNC 0x0043d5b0 END

// !FUNC 0x0043d6a0 BEGIN
    COPY_KERNEL(Copy, Indexed4, BGR24, COPY_WIDE)
// !FUNC 0x0043d6a0 END

// !FUNC 0x0043d770 BEGIN
    COPY_KERNEL(Copy, Indexed4, BGRA32, COPY_COLOR)
// !FUNC 0x0043d770 END

// !FUNC 0x0043d840 BEGIN
    COPY_KERNEL(Copy, Indexed8, Indexed8, COPY_IDENTICAL)
// !FUNC 0x0043d840 END

// !FUNC 0x0043d8d0 BEGIN
    COPY_KERNEL(Copy, Indexed8, RGB565, COPY_COLOR)
// !FUNC 0x0043d8d0 END

// !FUNC 0x0043d990 BEGIN
    COPY_KERNEL(Copy, Indexed8, BGR24, COPY_COLOR)
// !FUNC 0x0043d990 END

// !FUNC 0x0043da40 BEGIN
    COPY_KERNEL(Copy, Indexed8, BGRA32, COPY_COLOR)
// !FUNC 0x0043da40 END

// !FUNC 0x0043dae0 BEGIN
    COPY_KERNEL(Copy, RGB565, Indexed8, COPY_QUANTIZED)
// !FUNC 0x0043dae0 END

// !FUNC 0x0043dbc0 BEGIN
    COPY_KERNEL(Copy, RGB565, RGB565, COPY_IDENTICAL)
// !FUNC 0x0043dbc0 END

// !FUNC 0x0043dc60 BEGIN
    COPY_KERNEL(Copy, RGB565, BGR24, COPY_COLOR)
// !FUNC 0x0043dc60 END

// !FUNC 0x0043dd30 BEGIN
    COPY_KERNEL(Copy, RGB565, BGRA32, COPY_COLOR)
// !FUNC 0x0043dd30 END

// !FUNC 0x0043de00 BEGIN
    COPY_KERNEL(Copy, BGR24, Indexed8, COPY_QUANTIZED)
// !FUNC 0x0043de00 END

// !FUNC 0x0043dec0 BEGIN
    COPY_KERNEL(Copy, BGR24, RGB565, COPY_COLOR)
// !FUNC 0x0043dec0 END

// !FUNC 0x0043df90 BEGIN
    COPY_KERNEL(Copy, BGR24, BGR24, COPY_IDENTICAL)
// !FUNC 0x0043df90 END

// !FUNC 0x0043e040 BEGIN
    COPY_KERNEL(Copy, BGR24, BGRA32, COPY_COLOR)
// !FUNC 0x0043e040 END

// !FUNC 0x0043e0f0 BEGIN
    COPY_KERNEL(Copy, BGRA32, Indexed8, COPY_QUANTIZED)
// !FUNC 0x0043e0f0 END

// !FUNC 0x0043e1a0 BEGIN
    COPY_KERNEL(Copy, BGRA32, RGB565, COPY_COLOR)
// !FUNC 0x0043e1a0 END

// !FUNC 0x0043e260 BEGIN
    COPY_KERNEL(Copy, BGRA32, BGR24, COPY_COLOR)
// !FUNC 0x0043e260 END

// !FUNC 0x0043e310 BEGIN
    COPY_KERNEL(Copy, BGRA32, BGRA32, COPY_IDENTICAL)
// !FUNC 0x0043e310 END

// !FUNC 0x0043e3b0 BEGIN
    COPY_KERNEL(CopyKeyed, Indexed1, RGB565, KEY_COLOR)
// !FUNC 0x0043e3b0 END

// !FUNC 0x0043e4a0 BEGIN
    COPY_KERNEL(CopyKeyed, Indexed1, BGR24, KEY_PALETTE)
// !FUNC 0x0043e4a0 END

// !FUNC 0x0043e580 BEGIN
    COPY_KERNEL(CopyKeyed, Indexed1, BGRA32, KEY_PALETTE)
// !FUNC 0x0043e580 END

// !FUNC 0x0043e650 BEGIN
    COPY_KERNEL(CopyKeyed, Indexed2, RGB565, KEY_COLOR)
// !FUNC 0x0043e650 END

// !FUNC 0x0043e740 BEGIN
    COPY_KERNEL(CopyKeyed, Indexed2, BGR24, KEY_PALETTE)
// !FUNC 0x0043e740 END

// !FUNC 0x0043e820 BEGIN
    COPY_KERNEL(CopyKeyed, Indexed2, BGRA32, KEY_PALETTE)
// !FUNC 0x0043e820 END

// !FUNC 0x0043e8f0 BEGIN
    COPY_KERNEL(CopyKeyed, Indexed4, RGB565, KEY_COLOR)
// !FUNC 0x0043e8f0 END

// !FUNC 0x0043e9e0 BEGIN
    COPY_KERNEL(CopyKeyed, Indexed4, BGR24, KEY_PALETTE)
// !FUNC 0x0043e9e0 END

// !FUNC 0x0043eac0 BEGIN
    COPY_KERNEL(CopyKeyed, Indexed4, BGRA32, KEY_PALETTE)
// !FUNC 0x0043eac0 END

// !FUNC 0x0043eb90 BEGIN
    COPY_KERNEL(CopyKeyed, Indexed8, RGB565, KEY_COLOR)
// !FUNC 0x0043eb90 END

// !FUNC 0x0043ec60 BEGIN
    COPY_KERNEL(CopyKeyed, Indexed8, BGR24, KEY_PALETTE)
// !FUNC 0x0043ec60 END

// !FUNC 0x0043ed10 BEGIN
    COPY_KERNEL(CopyKeyed, Indexed8, BGRA32, KEY_COLOR)
// !FUNC 0x0043ed10 END

// !FUNC 0x0043edc0 BEGIN
    COPY_KERNEL(CopyKeyed, RGB565, RGB565, KEY_RGB565)
// !FUNC 0x0043edc0 END

// !FUNC 0x0043ee60 BEGIN
    COPY_KERNEL(CopyKeyed, RGB565, BGR24, KEY_COLOR)
// !FUNC 0x0043ee60 END

// !FUNC 0x0043ef30 BEGIN
    COPY_KERNEL(CopyKeyed, RGB565, BGRA32, KEY_COLOR)
// !FUNC 0x0043ef30 END

// !FUNC 0x0043f000 BEGIN
    COPY_KERNEL(CopyKeyed, BGR24, RGB565, KEY_COLOR)
// !FUNC 0x0043f000 END

// !FUNC 0x0043f0d0 BEGIN
    COPY_KERNEL(CopyKeyed, BGR24, BGR24, KEY_COLOR)
// !FUNC 0x0043f0d0 END

// !FUNC 0x0043f190 BEGIN
    COPY_KERNEL(CopyKeyed, BGR24, BGRA32, KEY_COLOR)
// !FUNC 0x0043f190 END

// !FUNC 0x0043f240 BEGIN
    COPY_KERNEL(CopyKeyed, BGRA32, RGB565, KEY_COLOR)
// !FUNC 0x0043f240 END

// !FUNC 0x0043f310 BEGIN
    COPY_KERNEL(CopyKeyed, BGRA32, BGR24, KEY_COLOR)
// !FUNC 0x0043f310 END

// !FUNC 0x0043f3c0 BEGIN
    COPY_KERNEL(CopyKeyed, BGRA32, BGRA32, KEY_COLOR)
// !FUNC 0x0043f3c0 END

// !FUNC 0x0043f470 BEGIN
    OPACITY_KERNEL(Indexed1, RGB565)
// !FUNC 0x0043f470 END

// !FUNC 0x0043f630 BEGIN
    OPACITY_KERNEL(Indexed1, BGR24)
// !FUNC 0x0043f630 END

// !FUNC 0x0043f7c0 BEGIN
    OPACITY_KERNEL(Indexed1, BGRA32)
// !FUNC 0x0043f7c0 END

// !FUNC 0x0043f940 BEGIN
    OPACITY_KERNEL(Indexed2, RGB565)
// !FUNC 0x0043f940 END

// !FUNC 0x0043fb00 BEGIN
    OPACITY_KERNEL(Indexed2, BGR24)
// !FUNC 0x0043fb00 END

// !FUNC 0x0043fc90 BEGIN
    OPACITY_KERNEL(Indexed2, BGRA32)
// !FUNC 0x0043fc90 END

// !FUNC 0x0043fe10 BEGIN
    OPACITY_KERNEL(Indexed4, RGB565)
// !FUNC 0x0043fe10 END

// !FUNC 0x0043ffd0 BEGIN
    OPACITY_KERNEL(Indexed4, BGR24)
// !FUNC 0x0043ffd0 END

// !FUNC 0x00440160 BEGIN
    OPACITY_KERNEL(Indexed4, BGRA32)
// !FUNC 0x00440160 END

// !FUNC 0x004402e0 BEGIN
    OPACITY_KERNEL(Indexed8, RGB565)
// !FUNC 0x004402e0 END

// !FUNC 0x00440480 BEGIN
    OPACITY_KERNEL(Indexed8, BGR24)
// !FUNC 0x00440480 END

// !FUNC 0x004405f0 BEGIN
    OPACITY_KERNEL(Indexed8, BGRA32)
// !FUNC 0x004405f0 END

// !FUNC 0x00440740 BEGIN
    OPACITY_KERNEL(RGB565, RGB565)
// !FUNC 0x00440740 END

// !FUNC 0x00440900 BEGIN
    OPACITY_KERNEL(RGB565, BGR24)
// !FUNC 0x00440900 END

// !FUNC 0x00440a90 BEGIN
    OPACITY_KERNEL(RGB565, BGRA32)
// !FUNC 0x00440a90 END

// !FUNC 0x00440c10 BEGIN
    OPACITY_KERNEL(BGR24, RGB565)
// !FUNC 0x00440c10 END

// !FUNC 0x00440db0 BEGIN
    OPACITY_KERNEL(BGR24, BGR24)
// !FUNC 0x00440db0 END

// !FUNC 0x00440f20 BEGIN
    OPACITY_KERNEL(BGR24, BGRA32)
// !FUNC 0x00440f20 END

// !FUNC 0x00441080 BEGIN
    OPACITY_KERNEL(BGRA32, RGB565)
// !FUNC 0x00441080 END

// !FUNC 0x00441220 BEGIN
    OPACITY_KERNEL(BGRA32, BGR24)
// !FUNC 0x00441220 END

// !FUNC 0x00441390 BEGIN
    OPACITY_KERNEL(BGRA32, BGRA32)
// !FUNC 0x00441390 END

// !FUNC 0x004414e0 BEGIN
    MASK_KERNEL(BlendMask, Indexed1, RGB565)
// !FUNC 0x004414e0 END

// !FUNC 0x004416a0 BEGIN
    MASK_KERNEL(BlendMask, Indexed1, BGR24)
// !FUNC 0x004416a0 END

// !FUNC 0x00441830 BEGIN
    MASK_KERNEL(BlendMask, Indexed1, BGRA32)
// !FUNC 0x00441830 END

// !FUNC 0x004419b0 BEGIN
    MASK_KERNEL(BlendMask, Indexed2, RGB565)
// !FUNC 0x004419b0 END

// !FUNC 0x00441b70 BEGIN
    MASK_KERNEL(BlendMask, Indexed2, BGR24)
// !FUNC 0x00441b70 END

// !FUNC 0x00441d00 BEGIN
    MASK_KERNEL(BlendMask, Indexed2, BGRA32)
// !FUNC 0x00441d00 END

// !FUNC 0x00441e80 BEGIN
    MASK_KERNEL(BlendMask, Indexed4, RGB565)
// !FUNC 0x00441e80 END

// !FUNC 0x00442040 BEGIN
    MASK_KERNEL(BlendMask, Indexed4, BGR24)
// !FUNC 0x00442040 END

// !FUNC 0x004421d0 BEGIN
    MASK_KERNEL(BlendMask, Indexed4, BGRA32)
// !FUNC 0x004421d0 END

// !FUNC 0x00442350 BEGIN
    MASK_KERNEL(BlendMask, Indexed8, RGB565)
// !FUNC 0x00442350 END

// !FUNC 0x004424f0 BEGIN
    MASK_KERNEL(BlendMask, Indexed8, BGR24)
// !FUNC 0x004424f0 END

// !FUNC 0x00442650 BEGIN
    MASK_KERNEL(BlendMask, Indexed8, BGRA32)
// !FUNC 0x00442650 END

// !FUNC 0x004427a0 BEGIN
    MASK_KERNEL(BlendMask, RGB565, RGB565)
// !FUNC 0x004427a0 END

// !FUNC 0x00442960 BEGIN
    MASK_KERNEL(BlendMask, RGB565, BGR24)
// !FUNC 0x00442960 END

// !FUNC 0x00442af0 BEGIN
    MASK_KERNEL(BlendMask, RGB565, BGRA32)
// !FUNC 0x00442af0 END

// !FUNC 0x00442c60 BEGIN
    MASK_KERNEL(BlendMask, BGR24, RGB565)
// !FUNC 0x00442c60 END

// !FUNC 0x00442e00 BEGIN
    MASK_KERNEL(BlendMask, BGR24, BGR24)
// !FUNC 0x00442e00 END

// !FUNC 0x00442f70 BEGIN
    MASK_KERNEL(BlendMask, BGR24, BGRA32)
// !FUNC 0x00442f70 END

// !FUNC 0x004430d0 BEGIN
    MASK_KERNEL(BlendMask, BGRA32, RGB565)
// !FUNC 0x004430d0 END

// !FUNC 0x00443270 BEGIN
    MASK_KERNEL(BlendMask, BGRA32, BGR24)
// !FUNC 0x00443270 END

// !FUNC 0x004433d0 BEGIN
    MASK_KERNEL(BlendMask, BGRA32, BGRA32)
// !FUNC 0x004433d0 END

// !FUNC 0x00443520 BEGIN
    MASK_KERNEL(BlendMaskOpacity, Indexed1, RGB565)
// !FUNC 0x00443520 END

// !FUNC 0x00443700 BEGIN
    MASK_KERNEL(BlendMaskOpacity, Indexed1, BGR24)
// !FUNC 0x00443700 END

// !FUNC 0x004438a0 BEGIN
    MASK_KERNEL(BlendMaskOpacity, Indexed1, BGRA32)
// !FUNC 0x004438a0 END

// !FUNC 0x00443a30 BEGIN
    MASK_KERNEL(BlendMaskOpacity, Indexed2, RGB565)
// !FUNC 0x00443a30 END

// !FUNC 0x00443c10 BEGIN
    MASK_KERNEL(BlendMaskOpacity, Indexed2, BGR24)
// !FUNC 0x00443c10 END

// !FUNC 0x00443db0 BEGIN
    MASK_KERNEL(BlendMaskOpacity, Indexed2, BGRA32)
// !FUNC 0x00443db0 END

// !FUNC 0x00443f40 BEGIN
    MASK_KERNEL(BlendMaskOpacity, Indexed4, RGB565)
// !FUNC 0x00443f40 END

// !FUNC 0x00444120 BEGIN
    MASK_KERNEL(BlendMaskOpacity, Indexed4, BGR24)
// !FUNC 0x00444120 END

// !FUNC 0x004442c0 BEGIN
    MASK_KERNEL(BlendMaskOpacity, Indexed4, BGRA32)
// !FUNC 0x004442c0 END

// !FUNC 0x00444450 BEGIN
    MASK_KERNEL(BlendMaskOpacity, Indexed8, RGB565)
// !FUNC 0x00444450 END

// !FUNC 0x00444600 BEGIN
    MASK_KERNEL(BlendMaskOpacity, Indexed8, BGR24)
// !FUNC 0x00444600 END

// !FUNC 0x00444780 BEGIN
    MASK_KERNEL(BlendMaskOpacity, Indexed8, BGRA32)
// !FUNC 0x00444780 END

// !FUNC 0x004448f0 BEGIN
    MASK_KERNEL(BlendMaskOpacity, RGB565, RGB565)
// !FUNC 0x004448f0 END

// !FUNC 0x00444ac0 BEGIN
    MASK_KERNEL(BlendMaskOpacity, RGB565, BGR24)
// !FUNC 0x00444ac0 END

// !FUNC 0x00444c60 BEGIN
    MASK_KERNEL(BlendMaskOpacity, RGB565, BGRA32)
// !FUNC 0x00444c60 END

// !FUNC 0x00444df0 BEGIN
    MASK_KERNEL(BlendMaskOpacity, BGR24, RGB565)
// !FUNC 0x00444df0 END

// !FUNC 0x00444fb0 BEGIN
    MASK_KERNEL(BlendMaskOpacity, BGR24, BGR24)
// !FUNC 0x00444fb0 END

// !FUNC 0x00445130 BEGIN
    MASK_KERNEL(BlendMaskOpacity, BGR24, BGRA32)
// !FUNC 0x00445130 END

// !FUNC 0x004452a0 BEGIN
    MASK_KERNEL(BlendMaskOpacity, BGRA32, RGB565)
// !FUNC 0x004452a0 END

// !FUNC 0x00445450 BEGIN
    MASK_KERNEL(BlendMaskOpacity, BGRA32, BGR24)
// !FUNC 0x00445450 END

// !FUNC 0x004455d0 BEGIN
    MASK_KERNEL(BlendMaskOpacity, BGRA32, BGRA32)
// !FUNC 0x004455d0 END

#undef MASK_KERNEL
#undef OPACITY_BlendMaskOpacity
#undef OPACITY_BlendMask
#undef OPACITY_KERNEL
#undef BLEND_PIXEL
#undef COPY_KERNEL
#undef KEY_RGB565
#undef KEY_PALETTE
#undef KEY_COLOR
#undef COPY_IDENTICAL
#undef COPY_WIDE
#undef COPY_COLOR
#undef COPY_QUANTIZED
#undef COPY_INDEX
#undef RASTER_END
#undef RASTER_START
#undef ARGS_BlendMaskOpacity
#undef ARGS_BlendMask
#undef ARGS_Blend
#undef ARGS_CopyKeyed
#undef ARGS_Copy
#undef RASTER_ARGS
#undef STORE_BGRA32
#undef STORE_BGR24
#undef STORE_RGB565
#undef STORE_Indexed8
#undef FIND_INDEX
#undef DECODE_BGRA32
#undef DECODE_BGR24
#undef DECODE_RGB565
#undef DECODE_Indexed8
#undef DECODE_Indexed4
#undef DECODE_Indexed2
#undef DECODE_Indexed1
#undef DECODE_INDEX
#undef DECODE_CACHED
#undef TEST_KEY
#undef LOAD_BGRA32
#undef LOAD_BGR24
#undef LOAD_RGB565
#undef LOAD_RGB565_KEYED
#undef LOAD_Indexed8
#undef LOAD_Indexed4
#undef LOAD_Indexed2
#undef LOAD_Indexed1
#undef LOAD_PACKED
#undef BLEND_BlendMaskOpacity
#undef BLEND_BlendMask
#undef BLEND_MASKED_PIXEL
#undef LOAD_BLEND_MASK
#undef BLEND_Blend
#undef BLEND_WITH_OPACITY
#undef BLEND_CHANNEL
#undef BLEND_COLUMN
#undef READ_BACKGROUND_BGRA32
#undef READ_BACKGROUND_BGR24
#undef READ_BACKGROUND_RGB565
#undef READ_BGR24
#undef EXPAND_RGB565
#undef COPY_ROW
#undef ROW_END
#undef ADVANCE_PLANES
#undef NEXT_PIXEL
#undef BYTES_BGRA32
#undef BYTES_BGR24
#undef BYTES_RGB565
#undef BYTES_Indexed8
#undef ADVANCE_BGRA32
#undef ADVANCE_BGR24
#undef ADVANCE_RGB565
#undef ADVANCE_Indexed8
#undef ADVANCE_Indexed4
#undef ADVANCE_Indexed2
#undef ADVANCE_Indexed1
#undef ADVANCE_PACKED
#undef ROW_START
#undef PLANES
#undef SET_OPACITY
#undef START_BGRA32
#undef START_BGR24
#undef START_RGB565
#undef START_Indexed8
#undef START_Indexed4
#undef START_Indexed2
#undef START_Indexed1
#undef START_PACKED
#undef START_MASK
#undef LEFT_BGRA32
#undef LEFT_BGR24
#undef LEFT_RGB565
#undef LEFT_Indexed8
#undef TOP
#undef SPAN
#undef SCALE_BGRA32
#undef SCALE_BGR24
#undef SCALE_RGB565
#undef SCALE_Indexed8
#undef SKIP_BGRA32
#undef SKIP_BGR24
#undef SKIP_RGB565
#undef SKIP_Indexed8
#undef SKIP_Indexed4
#undef SKIP_Indexed2
#undef SKIP_Indexed1
#undef PACKED_SKIP
#undef WIDTH
#endif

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
