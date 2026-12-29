#include "CDSBlit.h"

#if defined(_MSC_VER) && defined(_M_IX86)

// The x86 fills take nonempty, clipped bounds. EDI walks the destination,
// ECX counts pixels and ESI counts rectangle rows. These leaf loops use the
// two dwords immediately below ESP as temporary storage between pushes.

#define ADD_X_16(left)                  \
    __asm add eax, left                 \
    __asm add eax, left

#define ADD_X_24(left)                  \
    ADD_X_16(left)                      \
    __asm add eax, left

#define ADD_X_32(left)                  \
    __asm mov ecx, left                 \
    __asm shl ecx, 2                    \
    __asm add eax, ecx

#define FIRST_PIXEL(bits, left, top)    \
    __asm mov edi, plane                \
    __asm mov eax, top                  \
    __asm imul stride                   \
    ADD_X_##bits(left)                  \
    __asm add edi, eax

// EAX holds a BGR color. Shift green separately so its six bits sit
// just above the five bits of blue when packing a 565 pixel.
#define PACK_16()                       \
    __asm shr ah, 2                     \
    __asm shr eax, 3                    \
    __asm mov [esp-4], eax              \
    __asm shr eax, 5                    \
    __asm and eax, 0f800h               \
    __asm mov [esp-8], eax              \
    __asm mov eax, [esp-4]              \
    __asm and eax, 07ffh                \
    __asm or eax, [esp-8]

#define PACK_24()
#define PACK_32()

#define READ_16()                       \
    __asm xor eax, eax                  \
    __asm mov ax, [edi]                 \
    __asm mov [esp-4], eax              \
    __asm and eax, 0f800h               \
    __asm shl eax, 8                    \
    __asm mov [esp-8], eax              \
    __asm mov eax, [esp-4]              \
    __asm and eax, 07ffh                \
    __asm shl ax, 3                     \
    __asm shl ah, 2                     \
    __asm or eax, [esp-8]

#define READ_24()                       \
    __asm xor eax, eax                  \
    __asm mov al, [edi+2]               \
    __asm shl eax, 16                   \
    __asm mov ax, [edi]

#define READ_32()                       \
    __asm mov eax, [edi]

#define WRITE_16()                      \
    __asm mov [edi], ax

#define WRITE_24()                      \
    __asm mov [edi], ax                 \
    __asm shr eax, 16                   \
    __asm mov [edi+2], al

#define WRITE_32()                      \
    __asm mov [edi], eax

// Replace each source opacity with the destination weight once per fill.
#define INVERT_OPACITY(channel)         \
    __asm mov eax, 255                  \
    __asm sub al, [esp-4+channel]       \
    __asm mov [esp-4+channel], al

#define PREPARE_BLEND()                 \
    __asm mov eax, alpha                \
    __asm mov [esp-4], eax              \
    INVERT_OPACITY(0)                   \
    INVERT_OPACITY(1)                   \
    INVERT_OPACITY(2)                   \
    __asm mov eax, [esp-4]              \
    __asm mov alpha, eax                \
    __asm mov ebx, color

// [esp] is the source and [esp+4] is the destination. Each row of the
// signed difference table contains 256 shorts indexed by weight.
#define BLEND_CHANNEL(channel)          \
    __asm mov eax, alpha                \
    __asm shr eax, channel * 8          \
    __asm and eax, 255                  \
    __asm shl eax, 1                    \
    __asm add eax, DAT_004b84f8         \
    __asm mov [esp-4], eax              \
    __asm xor eax, eax                  \
    __asm xor ebx, ebx                  \
    __asm mov bl, [esp+channel]         \
    __asm mov al, [esp+4+channel]       \
    __asm sub eax, ebx                  \
    __asm add eax, 255                  \
    __asm shl eax, 9                    \
    __asm add eax, [esp-4]              \
    __asm add bx, [eax]                 \
    __asm mov [esp+4+channel], bl

// Only the BGR bytes are blended, preserving the high byte on 32-bit planes.
#define BLEND_PIXELS(bits, step)        \
    __asm blendPixel:                   \
    READ_##bits()                       \
    __asm push eax                      \
    __asm push ebx                      \
    BLEND_CHANNEL(0)                    \
    BLEND_CHANNEL(1)                    \
    BLEND_CHANNEL(2)                    \
    __asm pop ebx                       \
    __asm pop eax                       \
    PACK_##bits()                       \
    WRITE_##bits()                      \
    __asm add edi, step                 \
    __asm dec ecx                       \
    __asm jnz blendPixel

// Opaque 565 spans store two copies at a time, then a possible odd pixel.
#define SOLID_ROW_16()                  \
    __asm push ax                       \
    __asm shl eax, 16                   \
    __asm pop ax                        \
    __asm mov [esp-4], ecx              \
    __asm shr ecx, 1                    \
    __asm rep stosd                     \
    __asm mov ecx, [esp-4]              \
    __asm and ecx, 1                    \
    __asm rep stosw

#define SOLID_ROW_24()                  \
    __asm mov edx, eax                  \
    __asm shr edx, 16                   \
    __asm solidPixel:                   \
    __asm mov [edi], ax                 \
    __asm mov [edi+2], dl               \
    __asm add edi, 3                    \
    __asm dec ecx                       \
    __asm jnz solidPixel

#define SOLID_ROW_32()                  \
    __asm rep stosd

#define CHECK_ALPHA()                   \
    __asm mov eax, alpha                \
    __asm cmp eax, 0                    \
    __asm je done

#define START_LINE(bits)                \
    CHECK_ALPHA()                       \
    __asm cmp eax, 0ffffffh             \
    __asm jne blend                     \
    FIRST_PIXEL(bits, x, y)             \
    __asm mov eax, color                \
    PACK_##bits()

#define BLEND_LINE(bits, from, to, step) \
    __asm jmp done                       \
    __asm blend:                         \
    FIRST_PIXEL(bits, x, y)              \
    PREPARE_BLEND()                      \
    __asm mov ecx, to                    \
    __asm sub ecx, from                  \
    BLEND_PIXELS(bits, step)             \
    __asm done:

#define FILL_COLUMN(bits)               \
    START_LINE(bits)                    \
    __asm mov color, eax                \
    __asm mov ecx, endY                 \
    __asm sub ecx, y                    \
    __asm solidPixel:                   \
    __asm mov eax, color                \
    WRITE_##bits()                      \
    __asm add edi, stride               \
    __asm dec ecx                       \
    __asm jnz solidPixel                \
    BLEND_LINE(bits, y, endY, stride)

#define FILL_SPAN(bits)                 \
    START_LINE(bits)                    \
    __asm mov ecx, endX                 \
    __asm sub ecx, x                    \
    SOLID_ROW_##bits()                  \
    BLEND_LINE(bits, x, endX, bits / 8)

// Advance past the remainder of each scanline after painting width pixels.
#define ROW_SKIP_16()                   \
    __asm add eax, eax                  \
    __asm sub ebx, eax

#define ROW_SKIP_24()                   \
    __asm sub ebx, eax                  \
    __asm sub ebx, eax                  \
    __asm sub ebx, eax

#define ROW_SKIP_32()                   \
    __asm shl eax, 2                    \
    __asm sub ebx, eax

#define RECT_WIDTH()                    \
    __asm mov ebx, area                 \
    __asm mov eax, [ebx]RECT.right      \
    __asm sub eax, [ebx]RECT.left

#define NEXT_ROW(label)                 \
    __asm add edi, rowSkip              \
    __asm dec esi                       \
    __asm jnz label

#define FILL_RECT(bits)                              \
    int rowSkip, width;                              \
    CHECK_ALPHA()                                    \
    RECT_WIDTH()                                     \
    __asm mov ebx, stride                            \
    ROW_SKIP_##bits()                                \
    __asm mov rowSkip, ebx                           \
    RECT_WIDTH()                                     \
    __asm mov width, eax                             \
    __asm mov esi, [ebx]RECT.bottom                  \
    __asm sub esi, [ebx]RECT.top                     \
    __asm mov ebx, area                              \
    FIRST_PIXEL(bits, [ebx]RECT.left, [ebx]RECT.top) \
    __asm cmp alpha, 0ffffffh                        \
    __asm jne blend                                  \
    __asm mov eax, color                             \
    PACK_##bits()                                    \
    __asm solidRow:                                  \
    __asm mov ecx, width                             \
    SOLID_ROW_##bits()                               \
    NEXT_ROW(solidRow)                               \
    __asm jmp done                                   \
    __asm blend:                                     \
    PREPARE_BLEND()                                  \
    __asm blendRow:                                  \
    __asm mov ecx, width                             \
    BLEND_PIXELS(bits, bits / 8)                     \
    NEXT_ROW(blendRow)                               \
    __asm done:

#else

namespace {

inline uint Read565(const uchar* pixel) {
    uint packed = pixel[0] | (pixel[1] << 8);
    return ((packed & 0xf800) << 8) | ((packed & 0x07e0) << 5) | ((packed & 0x001f) << 3);
}

inline void Write565(uchar* pixel, uint color) {
    uint packed = ((color >> 8) & 0xf800) | ((color >> 5) & 0x07e0) | ((color >> 3) & 0x001f);
    pixel[0] = static_cast<uchar>(packed);
    pixel[1] = static_cast<uchar>(packed >> 8);
}

// Each color component has its own opacity. The table stores signed
// differences scaled by the remaining destination weight.
inline uchar BlendComponent(const short* table, int dest, int source, int opacity) {
    return static_cast<uchar>(source + table[(dest - source + 255) * 256 + 255 - opacity]);
}

template<int Bytes>
inline void Paint(uchar* pixel, uint color, int alpha) {
    if (alpha != 0xffffff) {
        const short* table = static_cast<const short*>(DAT_004b84f8);
        uint dest = Bytes == 2 ? Read565(pixel) :
            (pixel[0] | (pixel[1] << 8) | (pixel[2] << 16));
        uint result = 0;
        for (int shift = 0; shift < 24; shift += 8) {
            uint component = BlendComponent(table, (dest >> shift) & 255,
                                            (color >> shift) & 255, (alpha >> shift) & 255);
            result |= component << shift;
        }
        color = result;
    }
    if (Bytes == 2) {
        Write565(pixel, color);
    } else {
        pixel[0] = static_cast<uchar>(color);
        pixel[1] = static_cast<uchar>(color >> 8);
        pixel[2] = static_cast<uchar>(color >> 16);
        // Blended BGRA writes leave the destination high byte intact.
        if (Bytes == 4 && alpha == 0xffffff)
            pixel[3] = static_cast<uchar>(color >> 24);
    }
}

template<int Bytes>
inline void Fill(int left, int top, int right, int bottom, void* plane, int stride,
                 uint color, int alpha) {
    if (!alpha)
        return;
    for (int y = top; y < bottom; ++y) {
        uchar* row = static_cast<uchar*>(plane) + y * stride;
        for (int x = left; x < right; ++x)
            Paint<Bytes>(row + x * Bytes, color, alpha);
    }
}

template<int Bytes>
inline void Fill(const RECT* area, void* plane, int stride, uint color, int alpha) {
    // A fully transparent fill returns before reading either the bounds or the plane.
    if (alpha)
        Fill<Bytes>(area->left, area->top, area->right, area->bottom, plane, stride, color, alpha);
}

} // namespace

#define FILL_COLUMN(bits) Fill<bits / 8>(x, y, x + 1, endY, plane, stride, color, alpha)
#define FILL_SPAN(bits)   Fill<bits / 8>(x, y, endX, y + 1, plane, stride, color, alpha)
#define FILL_RECT(bits)   Fill<bits / 8>(area, plane, stride, color, alpha)

#endif

// !FUNC 0x00445740 BEGIN
/* 445740-445900 001C0 */
void CDSBlit::FillColumn16(int x, int y, int endY, void* plane, int stride, uint color, int alpha) {
    FILL_COLUMN(16);
}
// !FUNC 0x00445740 END

// !FUNC 0x00445900 BEGIN
/* 445900-445A6E 0016E */
void CDSBlit::FillColumn24(int x, int y, int endY, void* plane, int stride, uint color, int alpha) {
    FILL_COLUMN(24);
}
// !FUNC 0x00445900 END

// !FUNC 0x00445a70 BEGIN
/* 445A70-445BC5 00155 */
void CDSBlit::FillColumn32(int x, int y, int endY, void* plane, int stride, uint color, int alpha) {
    FILL_COLUMN(32);
}
// !FUNC 0x00445a70 END

// !FUNC 0x00445bd0 BEGIN
/* 445BD0-445D9A 001CA */
void CDSBlit::FillSpan16(int x, int y, int endX, void* plane, int stride, uint color, int alpha) {
    FILL_SPAN(16);
}
// !FUNC 0x00445bd0 END

// !FUNC 0x00445da0 BEGIN
/* 445DA0-445F0A 0016A */
void CDSBlit::FillSpan24(int x, int y, int endX, void* plane, int stride, uint color, int alpha) {
    FILL_SPAN(24);
}
// !FUNC 0x00445da0 END

// !FUNC 0x00445f10 BEGIN
/* 445F10-446059 00149 */
void CDSBlit::FillSpan32(int x, int y, int endX, void* plane, int stride, uint color, int alpha) {
    FILL_SPAN(32);
}
// !FUNC 0x00445f10 END

// !FUNC 0x00446060 BEGIN
/* 446060-446250 001F0 */
void CDSBlit::FillRect16(const RECT* area, void* plane, int stride, uint color, int alpha) {
    FILL_RECT(16);
}
// !FUNC 0x00446060 END

// !FUNC 0x00446250 BEGIN
/* 446250-4463DE 0018E */
void CDSBlit::FillRect24(const RECT* area, void* plane, int stride, uint color, int alpha) {
    FILL_RECT(24);
}
// !FUNC 0x00446250 END

// !FUNC 0x004463e0 BEGIN
/* 4463E0-44654F 0016F */
void CDSBlit::FillRect32(const RECT* area, void* plane, int stride, uint color, int alpha) {
    FILL_RECT(32);
}
// !FUNC 0x004463e0 END
