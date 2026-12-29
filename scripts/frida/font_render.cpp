// x86 test adapter. Font, style and palette data originate in the game.
#include "CDSFont.h"
#include "CDSMemoryException.h"
#include "Runtime.h"
#include <malloc.h>

extern "C" uint (__stdcall *PTR_AtlGetThreadACPThunk_004afbfc)() = 0;

namespace {
    uchar* imageBase;
    uint blits;

    template<class Method>
    Method Original(uint address) {
        return reinterpret_cast<Method>(imageBase + (address - 0x400000));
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

// Use the original low-level rasterizer for both layout paths.
void IDSImage::BlitDispatch(const RECT* dest, IDSImage* source, const RECT* area, const uint* options) {
    typedef void (__thiscall *Method)(IDSImage*, const RECT*, IDSImage*, const RECT*, const uint*);
    ++blits;
    Original<Method>(0x4368d0)(this, dest, source, area, options);
}

extern "C" __declspec(dllexport) int __cdecl RenderText(uchar* base, CDSFont* font,
        const wchar_t* text, RECT* bounds, IDSImage* surface, uint* style, int reference) {
    imageBase = base;
    typedef uint (__stdcall *GetCodePage)();
    PTR_AtlGetThreadACPThunk_004afbfc = *Original<GetCodePage*>(0x4afbfc);
    blits = 0;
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
    return blits;
}
