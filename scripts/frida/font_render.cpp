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

// Check each raw index or color before and after each store. Comparing the
// entire allocation also covers neighboring packed pixels and row padding.
extern "C" __declspec(dllexport) int __cdecl CheckPixels(uchar* base, IDSImage* game,
        IDSImage* test, const uchar* expected, const uchar* actual, int size) {
    BindGame(base);
    typedef uint (__thiscall *Read)(IDSImage*, int, int);
    typedef bool (__thiscall *Write)(IDSImage*, int, int, uint);
    const Read read = Original<Read>(0x436130);
    const Write write = Original<Write>(0x436160);
    int count = 0;
    for (int y = 0; y < game->dimensions.y; ++y) {
        for (int x = 0; x < game->dimensions.x; ++x) {
            const uint colors[] = {0, 0xffffffff, 0x170b6f53u * (x + 1) + 0x8531fd27u * y};
            for (int i = 0; i < 3; ++i) {
                if (read(game, x, y) != test->ReadPixel(x, y))
                    return -1;
                if (!write(game, x, y, colors[i]) || !test->WritePixel(x, y, colors[i]))
                    return -2;
                if (read(game, x, y) != test->ReadPixel(x, y))
                    return -3;
                if (memcmp(expected, actual, size))
                    return -4;
                ++count;
            }
        }
    }
    return count;
}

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
