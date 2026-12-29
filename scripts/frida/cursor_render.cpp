// Test adapter for the cursor and scrollbar methods checked by cursor_render.py.
#include "CGunMouse.h"
#include "CDSImageMouse.h"
#include "CDSApp.h"
#include "CScrollBar.h"
#include "CControls.h"
#include <new>

CDSApp* dsApp = 0;
uint CDSApp::elapsedMilliseconds;

static uint cursorTick;

void CDSApp::UpdateClock() {
    elapsedMilliseconds = cursorTick;
}

namespace {
    uchar* imageBase;
    RECT* recordedRects;
    uint dirtyCount;
    struct Allocation {
        IDSImage* image;
        IDSImage::Point size;
        CDSRasterBlit::Format format;
        int stride;
    };
    Allocation trialImages[4];
    uint trialCount;
    bool trial;

    template<class Method>
    Method Original(uint address) {
        return reinterpret_cast<Method>(imageBase + (address - 0x400000));
    }
}

// The pinned game owns the locked DirectDraw surface and the source images.
// Both renderers use its pixel formats, clipping and blit implementations.
uchar* IDSImage::GetColorPlane() {
    typedef uchar* (__thiscall *Method)(IDSImage*);
    return Original<Method>(0x4360f0)(this);
}

void IDSImage::FreeBuffers() {
    typedef void (__thiscall *Method)(IDSImage*);
    Original<Method>(0x436d50)(this);
}

void IDSImage::Allocate(int width, int height, CDSRasterBlit::Format type, bool packed, int colors) {
    typedef void (__thiscall *Method)(IDSImage*, int, int, CDSRasterBlit::Format, bool, int);
    if (trial && trialCount < 4 && !pixels.get() && !mask.get())
        trialImages[trialCount++].image = this;
    Original<Method>(0x436f40)(this, width, height, type, packed, colors);
}

void IDSImage::BlitDispatch(const RECT* dest, IDSImage* source, const RECT* area, const IDSImage::BlitOptions* options) {
    typedef void (__thiscall *Method)(IDSImage*, const RECT*, IDSImage*, const RECT*, const IDSImage::BlitOptions*);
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

void CDSApp::AddDirtyRect(const RECT* area) {
    if (dirtyCount < 4)
        recordedRects[dirtyCount] = *area;
    ++dirtyCount;
}

extern "C" __declspec(dllexport) uint __cdecl RenderCursor(
        uchar* base, CDSApp* app, CGunMouse* mouse, uint tick, int erase, RECT* dirty, int firstUse) {
    imageBase = base;
    dsApp = app;
    cursorTick = tick;
    CDSApp::UpdateClock();
    recordedRects = dirty;
    dirtyCount = 0;
    trial = firstUse != 0;
    trialCount = 0;
    if (erase)
        mouse->CGunMouse::Erase();
    else
        mouse->CGunMouse::Draw();
    trial = false;
    // Drop only planes which the trial itself allocated on empty images.
    // The game's own Draw will allocate them again through the same owner.
    for (uint i = 0; i < trialCount; ++i) {
        Allocation& a = trialImages[i];
        a.size = a.image->dimensions;
        a.format = a.image->format;
        a.stride = a.image->stride;
        a.image->FreeBuffers();
    }
    return dirtyCount;
}

extern "C" __declspec(dllexport) int __cdecl CheckAllocations() {
    for (uint i = 0; i < trialCount; ++i) {
        const Allocation& a = trialImages[i];
        if (!a.image->GetColorPlane() || a.size != a.image->dimensions ||
            a.format != a.image->format || a.stride != a.image->stride)
            return -1;
    }
    return trialCount;
}

extern "C" __declspec(dllexport) CDSImageMouse* __cdecl OpenImageCursor() {
    typedef void* (__cdecl *Factory)();
    return static_cast<CDSImageMouse*>(Original<Factory>(0x42af00)());
}

extern "C" __declspec(dllexport) void __cdecl CloseImageCursor(CDSImageMouse* mouse) {
    mouse->ReleaseObject();
}

extern "C" __declspec(dllexport) uint __cdecl RenderImageCursor(
        CDSImageMouse* mouse, int native, int erase, RECT* dirty) {
    recordedRects = dirty;
    dirtyCount = 0;
    if (native) {
        if (erase)
            mouse->CDSImageMouse::Erase();
        else
            mouse->CDSImageMouse::Draw();
    } else {
        if (erase)
            mouse->Erase();
        else
            mouse->Draw();
    }
    return dirtyCount;
}

int ControlColor::GetTint(ushort flags) {
    typedef int (__cdecl *Method)(ushort);
    return Original<Method>(0x402f40)(flags);
}

// Use the original constructor to obtain the game's own nine images. The
// detached widget has no parent, so its screen coordinates equal its bounds.
extern "C" __declspec(dllexport) CScrollBar* __cdecl OpenBar(int horizontal) {
    typedef CScrollBar* (__thiscall *Construct)(void*, ViewRect, const uint*);
    typedef void (__thiscall *Update)(CDSView*, bool);
    ViewRect area(40, 70, horizontal ? 480 : 64, horizontal ? 94 : 420);
    void* storage = ::operator new(sizeof(CScrollBar));
    CScrollBar* bar = Original<Construct>(0x408370)(storage, area, 0);
    Original<Update>(0x42bf40)(bar, false);
    return bar;
}

extern "C" __declspec(dllexport) void __cdecl CloseBar(CScrollBar* bar) {
    typedef void (__thiscall *Destroy)(CScrollBar*);
    Original<Destroy>(0x404890)(bar);
    ::operator delete(bar);
}

extern "C" __declspec(dllexport) int __cdecl SetBar(
        CScrollBar* bar, int low, int high, int value, CScrollBar::Part part, int press) {
    typedef void (__thiscall *Range)(CScrollBar*, int, int);
    typedef int (__thiscall *SetValue)(CScrollBar*, int);
    typedef void (__thiscall *Drag)(CScrollBar*, CScrollBar::Part, const IDSImage::Point*);
    Original<Drag>(0x406810)(bar, CScrollBar::NoPart, 0);
    bar->OnMouseLeave(0);
    Original<Range>(0x4051d0)(bar, low, high);
    Original<SetValue>(0x404f70)(bar, value);
    if (part != CScrollBar::NoPart) {
        // Let the reconstructed hit test locate the requested part. The
        // original mouse handlers then select the image and nudge the value.
        const RECT& r = bar->GetBounds();
        IDSImage::Point point((r.left + r.right) / 2, (r.top + r.bottom) / 2);
        const bool horizontal = r.right - r.left > r.bottom - r.top;
        int& axis = horizontal ? point.x : point.y;
        const int end = horizontal ? r.right : r.bottom;
        for (axis = horizontal ? r.left : r.top; axis < end; ++axis) {
            if (bar->HitPart(&point) == part) {
                bar->OnMouseMove(&point);
                if (press)
                    Original<Drag>(0x406810)(bar, part, &point);
                break;
            }
        }
    }
    return bar->Value();
}

extern "C" __declspec(dllexport) void __cdecl RenderBar(CScrollBar* bar, int native) {
    if (native)
        bar->CScrollBar::Render();
    else
        bar->Render();
}
