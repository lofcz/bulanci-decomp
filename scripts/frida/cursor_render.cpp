// Test adapter for the four CGunMouse methods checked by cursor_render.py.
#include "CGunMouse.h"
#include "CDSApp.h"

extern "C" {
    CDSView* DAT_004b3b88;
    uint DAT_004b3bd8;
}

namespace {
    uchar* imageBase;
    RECT* recordedRects;
    uint dirtyCount;

    template<class Method>
    Method Original(uint address) {
        return reinterpret_cast<Method>(imageBase + (address - 0x400000));
    }
}

// The pinned game owns the locked DirectDraw surface and the source images.
// Both renderers use its pixel formats, clipping and blit implementations.
void* IDSImage::GetColorPlane() {
    typedef void* (__thiscall *Method)(IDSImage*);
    return Original<Method>(0x4360f0)(this);
}

void IDSImage::CDSImage_Allocate(int width, int height, int type, char packed, int colors) {
    typedef void (__thiscall *Method)(IDSImage*, int, int, int, char, int);
    Original<Method>(0x436f40)(this, width, height, type, packed, colors);
}

void IDSImage::BlitDispatch(const RECT* dest, IDSImage* source, const RECT* area, const uint* options) {
    typedef void (__thiscall *Method)(IDSImage*, const RECT*, IDSImage*, const RECT*, const uint*);
    Original<Method>(0x4368d0)(this, dest, source, area, options);
}

void IDSImage::DrawHorizontalLine(int x, int y, int endX, uint color, int alpha) {
    typedef void (__thiscall *Method)(IDSImage*, int, int, int, uint, int);
    Original<Method>(0x436310)(this, x, y, endX, color, alpha);
}

void IDSImage::DrawVerticalLine(int x, int y, int endY, uint color, int alpha) {
    typedef void (__thiscall *Method)(IDSImage*, int, int, int, uint, int);
    Original<Method>(0x436420)(this, x, y, endY, color, alpha);
}

void CDSApp::CDSApp_AddDirtyRect(const RECT* area) {
    if (dirtyCount < 4)
        recordedRects[dirtyCount] = *area;
    ++dirtyCount;
}

extern "C" __declspec(dllexport) uint __cdecl RenderCursor(
        uchar* base, CDSApp* app, CGunMouse* mouse, uint tick, int erase, RECT* dirty) {
    imageBase = base;
    DAT_004b3b88 = app;
    DAT_004b3bd8 = tick;
    recordedRects = dirty;
    dirtyCount = 0;
    if (erase)
        mouse->CGunMouse::Erase();
    else
        mouse->CGunMouse::Draw();
    return dirtyCount;
}
