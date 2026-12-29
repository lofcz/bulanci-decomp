// x86 test adapter. Font, style and palette data originate in the game.
#include "CDSFont.h"
#include "CDSMemoryException.h"
#include <string.h>

namespace {
    template<class Method>
    Method Original(uchar* base, uint address) {
        return reinterpret_cast<Method>(base + (address - 0x400000));
    }
}

void CDSMemoryException::ThrowBadAlloc(uint bytes) {
    throw bytes;
}

// Check each raw index or color before and after each store. Comparing the
// entire allocation also covers neighboring packed pixels and row padding.
extern "C" __declspec(dllexport) int __cdecl CheckPixels(uchar* base, IDSImage* game,
        IDSImage* test, const uchar* expected, const uchar* actual, int size) {
    typedef uint (__thiscall *Read)(IDSImage*, int, int);
    typedef bool (__thiscall *Write)(IDSImage*, int, int, uint);
    const Read read = Original<Read>(base, 0x436130);
    const Write write = Original<Write>(base, 0x436160);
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
        const RECT* dest, IDSImage* source, const RECT* area, const IDSImage::BlitOptions* options, int reference) {
    if (reference) {
        typedef void (__thiscall *Method)(IDSImage*, const RECT*, IDSImage*, const RECT*, const IDSImage::BlitOptions*);
        Original<Method>(base, 0x4368d0)(target, dest, source, area, options);
    } else {
        target->BlitDispatch(dest, source, area, options);
    }
}

extern "C" __declspec(dllexport) int __cdecl RenderText(uchar* base, CDSFont* font,
        const wchar_t* text, RECT* bounds, IDSImage* surface, uint* style, int reference) {
    try {
        if (reference) {
            typedef void (__thiscall *Method)(CDSFont*, const wchar_t*, RECT*, IDSImage*, uint*);
            Original<Method>(base, 0x4375e0)(font, text, bounds, surface, style);
        } else {
            font->LayOutAndRender(text, bounds, surface, style);
        }
    } catch (...) {
        return -1;
    }
    return 0;
}
