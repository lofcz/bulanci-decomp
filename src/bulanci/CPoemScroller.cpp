#include "CPoemScroller.h"
#include "CDSApp.h"
#include "CDSClassRegistry.h"
#include "CDSException.h"
#include "CDSStrmResInfo.h"
#include "CPoem.h"
#include "ViewRect.h"
#include "CDSRasterBlit.h"
#include <stdlib.h>
#include <string.h>

// !FUNC 0x0047c1a0 BEGIN
ClassRegEntry poemScrollerClass(CPoemScroller::ClassId, &viewClass, CPoemScroller::CreateObject);
// !FUNC 0x0047c1a0 END

// !FUNC 0x0047e440 BEGIN
// !FUNC 0x0047e440 END

// !FUNC 0x0047c1d0 BEGIN
CDSInterfaceLink poemScrollerUpdated(&poemScrollerClass, &updatedInterface,
    CastClassInterface<CPoemScroller, IDSUpdated>);
// !FUNC 0x0047c1d0 END

// !FUNC 0x004238d0 BEGIN
// !FUNC 0x004238d0 END

// !FUNC 0x0047e450 BEGIN
// !FUNC 0x0047e450 END

CDSObject* CPoemScroller::GetOwner() {
    return this;
}

void CPoemScroller::ReleaseObject() {
    delete this;
}

static inline int RectWidth(const RECT& area) { return area.right - area.left; }
static inline int RectHeight(const RECT& area) { return area.bottom - area.top; }
static inline int LimitLower(int value, int low) { return value > low ? value : low; }
static inline int LimitUpper(int value, int high) { return value <= high ? value : high; }

// !FUNC 0x004240f0 BEGIN
void CPoemScroller::Render() {
    IDSImage* screen = dsApp->GetBackBuffer();
    const IDSImage::Point& size = textImage->dimensions;
    int height = RectHeight(screenBounds);
    int x = (RectWidth(screenBounds) - size.x) / 2;

    if (scrollY < FadeHeight) {
        ViewRect area(0, -scrollY, size.x, FadeHeight - scrollY);
        fadeStrip.FillRect(0, 0, CDSRasterBlit::FullOpacity);
        fadeStrip.BlitDispatch(0, textImage, area.AsRect(), 0);
        area.MoveTo(screenBounds.left + x, screenBounds.top);
        fadeStrip.SetBlitMask(masks[TopFade].get());
        screen->BlitDispatch(area.AsRect(), &fadeStrip, 0, 0);
        fadeStrip.ClearMaskPointer();
    }

    if (LimitLower(scrollY, FadeHeight) < LimitUpper(size.y + scrollY, height - FadeHeight)) {
        ViewRect destination;
        destination.topLeft.Set(screenBounds.left + x, screenBounds.top + FadeHeight);
        destination.SetSize(size.x, height - 2 * FadeHeight);
        ViewRect source(destination);
        source.MoveTo(0, FadeHeight - scrollY);
        screen->BlitDispatch(destination.AsRect(), textImage, source.AsRect(), 0);
    }

    if (size.y + scrollY > height - FadeHeight) {
        ViewRect area(0, height - scrollY - FadeHeight, size.x, height - scrollY);
        fadeStrip.FillRect(0, 0, CDSRasterBlit::FullOpacity);
        fadeStrip.BlitDispatch(0, textImage, area.AsRect(), 0);
        area.MoveTo(screenBounds.left + x, screenBounds.bottom - FadeHeight);
        fadeStrip.SetBlitMask(masks[BottomFade].get());
        screen->BlitDispatch(area.AsRect(), &fadeStrip, 0, 0);
        fadeStrip.ClearMaskPointer();
    }
}
// !FUNC 0x004240f0 END

// !FUNC 0x00425060 BEGIN
void CPoemScroller::Reset() {
    Scheduler_SuspendSlot(ScrollTimer);
    font.Clear();
    for (int i = poems.size; i--; )
        PoemAt(i)->ReleaseObject();
    poems.Clear();
}
// !FUNC 0x00425060 END

// !FUNC 0x00425ca0 BEGIN
CPoemScroller::~CPoemScroller() {
    Reset();
}
// !FUNC 0x00425ca0 END

// !FUNC 0x00425da0 BEGIN
ClassRegEntry* CPoemScroller::GetObjectClassTable() {
    return &poemScrollerClass;
}
// !FUNC 0x00425da0 END

// !FUNC 0x00425db0 BEGIN
// !FUNC 0x00425db0 END

// !FUNC 0x00425dc0 BEGIN
// !FUNC 0x00425dc0 END

// !FUNC 0x00425dd0 BEGIN
// !FUNC 0x00425dd0 END

// !FUNC 0x00425de0 BEGIN
// !FUNC 0x00425de0 END

static inline int ScreenFormat() {
    return dsApp->GetBackBuffer()->format;
}

// !FUNC 0x00425df0 BEGIN
void CPoemScroller::PickNextPoem() {
    const int count = poems.size;
    poemIndex = count * rand() / (RAND_MAX + 1);
    scrollY = RectHeight(GetBounds());
    CPoem* poem = PoemAt(poemIndex);
    ViewRect area(0, 0, 0, 0);

    font->LayOutAndRender(poem->GetText(), area.AsRect(), 0, style);
    scrollEnd = -area.bottomRight.y;
    textImage = new CDSImage(area.bottomRight, ScreenFormat(), false);
    textImage->FillRect(0, 0, CDSRasterBlit::FullOpacity);
    textImage->colorKey = 0;
    font->LayOutAndRender(poem->GetText(), area.AsRect(), textImage, style);

    int width = textImage->dimensions.x;
    int maskSize = width * FadeHeight;
    masks[TopFade].allocate(maskSize);
    masks[BottomFade].allocate(maskSize);
    fadeStrip.CDSImage_Allocate(width, FadeHeight, textImage->format, false, IDSImage::DefaultColorCount);
    fadeStrip.colorKey = 0;
    uchar opacity = OpacityStep;
    int rows = FadeHeight;
    uchar* fadeIn = masks[TopFade].get();
    uchar* fadeOut = masks[BottomFade].get();
    while (rows--) {
        memset(fadeIn, opacity, width);
        memset(fadeOut, OpacityLevels - opacity, width);

        opacity += OpacityStep;
        fadeOut += width;
        fadeIn += width;
    }
}
// !FUNC 0x00425df0 END

// !FUNC 0x00426030 BEGIN
void CPoemScroller::OnTimer(uint) {
    if (--scrollY == scrollEnd)
        PickNextPoem();
    Invalidate(0, false);
}
// !FUNC 0x00426030 END

// !FUNC 0x004262c0 BEGIN
CPoemScroller::CPoemScroller() {
    colors[0] = CDSFont::TextStyle::UseGlyphColors;
    colors[1] = CDSFont::TextStyle::UseGlyphColors;
    bounds.SetOrigin(IDSImage::Point(10, 384));
    bounds.SetCorner(215, 550);
    IDSStorage* resources = dsApp->resources;
    CDSFont* face = static_cast<CDSFont*>(resources->GetResource(CStaticText::DefaultFont, 0));
    font.Reset(face);
    style.color = CDSFont::TextStyle::UseGlyphColors;
    style.flags = CDSFont::TextStyle::Fit;
    style.SetSpacing(1, 1);
    colors[0] = 0;
    colors[1] = 0xb0b0b0;
    style.colors = colors;
    try {
        int index = resources->GetCount();
        while (index--) {
            CDSStrmResInfo* entry = resources->GetEntry(index);
            if (entry->GetType() == CPoem::ClassId) {
                uint key = entry->resourceKey;
                poems.Insert(resources->GetResource(key, 0), 0, true);
            }
        }
    } catch (CDSException*) {
        Reset();
        throw;
    }
    Scheduler_RegisterEventSlot(ScrollTimer, ScrollIntervalMs, EventSlot::TrackTime | EventSlot::Repeat);
    Scheduler_SetEventLastFireMs(ScrollTimer, elapsedMilliseconds + InitialDelayMs);
    PickNextPoem();
}
// !FUNC 0x004262c0 END

// !FUNC 0x004264c5 BEGIN
// !FUNC 0x004264c5 END

// !FUNC 0x004264e0 BEGIN
// !FUNC 0x004264e0 END

// !FUNC 0x00426570 BEGIN
void* CPoemScroller::CreateObject() {
    return new CPoemScroller;
}
// !FUNC 0x00426570 END

