#include "CDSBlit.h"
#include "CDSRasterBlit.h"

using namespace CDSRasterBlit;
using namespace BlitColor;

#if defined(_MSC_VER) && defined(_M_IX86)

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

#define PACK_16()                       \
    __asm shr ah, GreenShift565 - BlueShift565 \
    __asm shr eax, BlueShift565         \
    __asm mov [esp-4], eax              \
    __asm shr eax, RedShift565 - BlueShift565 \
    __asm and eax, RedMask565           \
    __asm mov [esp-8], eax              \
    __asm mov eax, [esp-4]              \
    __asm and eax, GreenBlueMask565     \
    __asm or eax, [esp-8]

#define PACK_24()
#define PACK_32()

#define READ_16()                       \
    __asm xor eax, eax                  \
    __asm mov ax, [edi]                 \
    __asm mov [esp-4], eax              \
    __asm and eax, RedMask565           \
    __asm shl eax, RedShift565          \
    __asm mov [esp-8], eax              \
    __asm mov eax, [esp-4]              \
    __asm and eax, GreenBlueMask565     \
    __asm shl ax, BlueShift565          \
    __asm shl ah, GreenShift565 - BlueShift565 \
    __asm or eax, [esp-8]

#define READ_24()                       \
    __asm xor eax, eax                  \
    __asm mov al, [edi+Red]             \
    __asm shl eax, RedShift             \
    __asm mov ax, [edi]

#define READ_32()                       \
    __asm mov eax, [edi]

#define WRITE_16()                      \
    __asm mov [edi], ax

#define WRITE_24()                      \
    __asm mov [edi], ax                 \
    __asm shr eax, RedShift             \
    __asm mov [edi+Red], al

#define WRITE_32()                      \
    __asm mov [edi], eax

#define INVERT_OPACITY(channel)         \
    __asm mov eax, UCHAR_MAX            \
    __asm sub al, [esp-4+channel]       \
    __asm mov [esp-4+channel], al

#define PREPARE_BLEND()                 \
    __asm mov eax, alpha                \
    __asm mov [esp-4], eax              \
    INVERT_OPACITY(Blue)                \
    INVERT_OPACITY(Green)               \
    INVERT_OPACITY(Red)                 \
    __asm mov eax, [esp-4]              \
    __asm mov alpha, eax                \
    __asm mov ebx, color

#define BLEND_CHANNEL(channel)          \
    __asm mov eax, alpha                \
    __asm shr eax, channel * CHAR_BIT   \
    __asm and eax, UCHAR_MAX            \
    __asm shl eax, BlendEntryShift      \
    __asm add eax, alphaBlendTable         \
    __asm mov [esp-4], eax              \
    __asm xor eax, eax                  \
    __asm xor ebx, ebx                  \
    __asm mov bl, [esp+channel]         \
    __asm mov al, [esp+4+channel]       \
    __asm sub eax, ebx                  \
    __asm add eax, UCHAR_MAX            \
    __asm shl eax, BlendRowShift        \
    __asm add eax, [esp-4]              \
    __asm add bx, [eax]                 \
    __asm mov [esp+4+channel], bl

#define BLEND_PIXELS(bits, step)        \
    __asm blendPixel:                   \
    READ_##bits()                       \
    __asm push eax                      \
    __asm push ebx                      \
    BLEND_CHANNEL(Blue)                 \
    BLEND_CHANNEL(Green)                \
    BLEND_CHANNEL(Red)                  \
    __asm pop ebx                       \
    __asm pop eax                       \
    PACK_##bits()                       \
    WRITE_##bits()                      \
    __asm add edi, step                 \
    __asm dec ecx                       \
    __asm jnz blendPixel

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
    __asm shr edx, RedShift             \
    __asm solidPixel:                   \
    __asm mov [edi], ax                 \
    __asm mov [edi+Red], dl             \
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
    __asm cmp eax, FullOpacity          \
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
    __asm cmp alpha, FullOpacity                     \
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
    return UnpackRGB565(pixel[0] | (pixel[1] << CHAR_BIT));
}

inline void Write565(uchar* pixel, uint color) {
    const uint packed = PackRGB565(color);
    pixel[0] = static_cast<uchar>(packed);
    pixel[1] = static_cast<uchar>(packed >> CHAR_BIT);
}

inline uchar BlendComponent(const short* table, int background, int foreground, int opacity) {
    const int difference = background - foreground;
    const int weight = UCHAR_MAX - opacity;
    return static_cast<uchar>(foreground + table[(difference + UCHAR_MAX) * ChannelLevels + weight]);
}

template<int Bytes>
inline void Paint(uchar* pixel, uint color, int alpha) {
    if (alpha != FullOpacity) {
        const uint background = Bytes == 2 ? Read565(pixel) :
            (pixel[Blue] | (pixel[Green] << GreenShift) | (pixel[Red] << RedShift));
        uint result = 0;
        for (int shift = 0; shift < AlphaShift; shift += CHAR_BIT) {
            const uint component = BlendComponent(alphaBlendTable, (background >> shift) & UCHAR_MAX,
                (color >> shift) & UCHAR_MAX, (alpha >> shift) & UCHAR_MAX);
            result |= component << shift;
        }
        color = result;
    }
    if (Bytes == 2) {
        Write565(pixel, color);
    } else {
        pixel[Blue] = static_cast<uchar>(color);
        pixel[Green] = static_cast<uchar>(color >> GreenShift);
        pixel[Red] = static_cast<uchar>(color >> RedShift);
        if (Bytes == 4 && alpha == FullOpacity)
            pixel[Alpha] = static_cast<uchar>(color >> AlphaShift);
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
    if (alpha)
        Fill<Bytes>(area->left, area->top, area->right, area->bottom, plane, stride, color, alpha);
}

}

#define FILL_COLUMN(bits) Fill<bits / 8>(x, y, x + 1, endY, plane, stride, color, alpha)
#define FILL_SPAN(bits)   Fill<bits / 8>(x, y, endX, y + 1, plane, stride, color, alpha)
#define FILL_RECT(bits)   Fill<bits / 8>(area, plane, stride, color, alpha)

#endif

void CDSBlit::FillColumn16(int x, int y, int endY, void* plane, int stride, uint color, int alpha) {
    FILL_COLUMN(16);
}

void CDSBlit::FillColumn24(int x, int y, int endY, void* plane, int stride, uint color, int alpha) {
    FILL_COLUMN(24);
}

void CDSBlit::FillColumn32(int x, int y, int endY, void* plane, int stride, uint color, int alpha) {
    FILL_COLUMN(32);
}

void CDSBlit::FillSpan16(int x, int y, int endX, void* plane, int stride, uint color, int alpha) {
    FILL_SPAN(16);
}

void CDSBlit::FillSpan24(int x, int y, int endX, void* plane, int stride, uint color, int alpha) {
    FILL_SPAN(24);
}

void CDSBlit::FillSpan32(int x, int y, int endX, void* plane, int stride, uint color, int alpha) {
    FILL_SPAN(32);
}

void CDSBlit::FillRect16(const RECT* area, void* plane, int stride, uint color, int alpha) {
    FILL_RECT(16);
}

void CDSBlit::FillRect24(const RECT* area, void* plane, int stride, uint color, int alpha) {
    FILL_RECT(24);
}

void CDSBlit::FillRect32(const RECT* area, void* plane, int stride, uint color, int alpha) {
    FILL_RECT(32);
}
