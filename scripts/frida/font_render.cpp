// x86 test adapter. Font, style and palette data originate in the game.
#include "CDSFont.h"
#include "CDSMemoryException.h"
#include "Runtime.h"
#include "CDSRasterBlit.h"
#include <malloc.h>
#include <string.h>

extern "C" uint (__stdcall *PTR_AtlGetThreadACPThunk_004afbfc)() = 0;

namespace CDSRasterBlit {
    Opaque* opaque[TableSize];
    Keyed* keyed[TableSize];
    Opacity* opacity[TableSize];
    Mask* mask[TableSize];
    MaskOpacity* maskOpacity[TableSize];
}

namespace {
    uchar* imageBase;

    template<class Method>
    Method Original(uint address) {
        return reinterpret_cast<Method>(imageBase + (address - 0x400000));
    }

    template<class Kernel>
    void BindTable(Kernel* (&table)[CDSRasterBlit::TableSize], uint address) {
        memcpy(table, Original<const void*>(address), sizeof(table));
    }

    void BindGame(uchar* base) {
        if (imageBase == base)
            return;
        imageBase = base;
        BindTable(CDSRasterBlit::opaque, 0x4b08c8);
        BindTable(CDSRasterBlit::keyed, 0x4b09c8);
        BindTable(CDSRasterBlit::opacity, 0x4b0ac8);
        BindTable(CDSRasterBlit::mask, 0x4b0bc8);
        BindTable(CDSRasterBlit::maskOpacity, 0x4b0cc8);
    }
}

void* Runtime::MSVCRT::_calloc(size_t count, size_t size) {
    return calloc(count, size);
}

void* Runtime::MSVCRT::_recalloc(void* memory, size_t count, size_t size) {
    return ::_recalloc(memory, count, size);
}

void CDSMemoryException::ThrowBadAlloc(uint bytes) {
    throw bytes;
}

// Pixel access and conversion use the same seven read/write kernels as the game.
struct PixelOps {
    uint (__cdecl *read)(int, int, int, const void*);
    void (__cdecl *write)(int, int, uint, int, void*);
};

template<int Format>
static uint Read(int x, int y, int stride, const void* plane) {
    return Original<const PixelOps*>(0x4b0070)[Format].read(x, y, stride, plane);
}

template<int Format>
static void Write(int x, int y, uint color, int stride, void* plane) {
    Original<const PixelOps*>(0x4b0070)[Format].write(x, y, color, stride, plane);
}

extern const PixelOps pixelOps_004b0070[] = {
    {Read<0>, Write<0>}, {Read<1>, Write<1>}, {Read<2>, Write<2>}, {Read<3>, Write<3>},
    {Read<4>, Write<4>}, {Read<5>, Write<5>}, {Read<6>, Write<6>}
};

extern "C" __declspec(dllexport) void __cdecl Blit(uchar* base, IDSImage* target,
        const RECT* dest, IDSImage* source, const RECT* area, const uint* options, int reference) {
    BindGame(base);
    if (reference) {
        typedef void (__thiscall *Method)(IDSImage*, const RECT*, IDSImage*, const RECT*, const uint*);
        Original<Method>(0x4368d0)(target, dest, source, area, options);
    } else {
        target->BlitDispatch(dest, source, area, options);
    }
}

extern "C" __declspec(dllexport) int __cdecl RenderText(uchar* base, CDSFont* font,
        const wchar_t* text, RECT* bounds, IDSImage* surface, uint* style, int reference) {
    BindGame(base);
    typedef uint (__stdcall *GetCodePage)();
    PTR_AtlGetThreadACPThunk_004afbfc = *Original<GetCodePage*>(0x4afbfc);
    try {
        if (reference) {
            typedef void (__thiscall *Method)(CDSFont*, const wchar_t*, RECT*, IDSImage*, uint*);
            Original<Method>(0x4375e0)(font, text, bounds, surface, style);
        } else {
            font->LayOutAndRender(text, bounds, surface, style);
        }
    } catch (...) {
        return -1;
    }
    return 0;
}
