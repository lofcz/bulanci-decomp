#include "CPoemScroller.h"
#include "CDSApp.h"
#include "CDSClassRegistry.h"
#include "CDSException.h"
#include "CDSStrmResInfo.h"
#include "CPoem.h"
#include "ViewRect.h"
#include "GameResource.h"
#include "DSRandom.h"
#include <string.h>

ClassRegEntry CPoemScroller::classInfo(ClassId, &CDSView::classInfo, CreateObject);

CDSInterfaceLink CPoemScroller::updatedLink(&classInfo, &IDSUpdated::interfaceInfo,
    CastClassInterface<CPoemScroller, IDSUpdated>);

CDSObject* CPoemScroller::GetOwner() {
    return this;
}

void CPoemScroller::ReleaseObject() {
    delete this;
}

static inline int LimitLower(int value, int low) {
    return value > low ? value : low;
}
static inline int LimitUpper(int value, int high) {
    return value <= high ? value : high;
}

void CPoemScroller::Render() {
    IDSImage* screen = dsApp->GetBackBuffer();
    const IDSImage::Point& size = textImage->dimensions;
    int height = screenBounds.Height();
    int x = (screenBounds.Width() - size.x) / 2;

    if (scrollY < FadeHeight) {
        ViewRect area(0, -scrollY, size.x, FadeHeight - scrollY);
        fadeStrip.FillRect(0, TextColorKey, CDSRasterBlit::FullOpacity);
        fadeStrip.BlitDispatch(0, textImage, area.AsRect(), 0);
        area.MoveTo(screenBounds.left + x, screenBounds.top);
        fadeStrip.SetBlitMask(masks[TopFade].get());
        screen->BlitDispatch(area.AsRect(), &fadeStrip, 0, 0);
        fadeStrip.ClearMaskPointer();
    }

    if (LimitLower(scrollY, FadeHeight) < LimitUpper(size.y + scrollY, height - FadeHeight)) {
        ViewRect destination;
        destination.topLeft.Set(screenBounds.left + x, screenBounds.top + FadeHeight);
        destination.SetSize(size.x, height - FadeCount * FadeHeight);
        ViewRect source(destination);
        source.MoveTo(0, FadeHeight - scrollY);
        screen->BlitDispatch(destination.AsRect(), textImage, source.AsRect(), 0);
    }

    if (size.y + scrollY > height - FadeHeight) {
        ViewRect area(0, height - scrollY - FadeHeight, size.x, height - scrollY);
        fadeStrip.FillRect(0, TextColorKey, CDSRasterBlit::FullOpacity);
        fadeStrip.BlitDispatch(0, textImage, area.AsRect(), 0);
        area.MoveTo(screenBounds.left + x, screenBounds.bottom - FadeHeight);
        fadeStrip.SetBlitMask(masks[BottomFade].get());
        screen->BlitDispatch(area.AsRect(), &fadeStrip, 0, 0);
        fadeStrip.ClearMaskPointer();
    }
}

void CPoemScroller::Reset() {
    SuspendSlot(ScrollTimer);
    font.Clear();
    for (int i = poems.size; i--;)
        PoemAt(i)->ReleaseObject();
    poems.Clear();
}

CPoemScroller::~CPoemScroller() {
    Reset();
}

ClassRegEntry* CPoemScroller::GetObjectClassTable() {
    return &classInfo;
}

static inline CDSRasterBlit::Format ScreenFormat() {
    return dsApp->GetBackBuffer()->format;
}

void CPoemScroller::PickNextPoem() {
    const int count = poems.size;
    poemIndex = DSRandom::Below(count);
    scrollY = GetBounds().Height();
    CPoem* poem = PoemAt(poemIndex);
    ViewRect area(0, 0, 0, 0);

    font->LayOutAndRender(poem->GetText(), area.AsRect(), 0, style);
    scrollEnd = -area.bottomRight.y;
    textImage = new CDSImage(area.bottomRight, ScreenFormat(), false);
    textImage->FillRect(0, TextColorKey, CDSRasterBlit::FullOpacity);
    textImage->colorKey = TextColorKey;
    font->LayOutAndRender(poem->GetText(), area.AsRect(), textImage, style);

    int width = textImage->dimensions.x;
    int maskSize = width * FadeHeight;
    masks[TopFade].allocate(maskSize);
    masks[BottomFade].allocate(maskSize);
    fadeStrip.Allocate(width, FadeHeight, textImage->format, false, IDSImage::DefaultColorCount);
    fadeStrip.colorKey = TextColorKey;
    uchar opacity = OpacityStep;
    int rows = FadeHeight;
    uchar* fadeIn = masks[TopFade].get();
    uchar* fadeOut = masks[BottomFade].get();
    while (rows--) {
        memset(fadeIn, opacity, width);
        memset(fadeOut, CDSRasterBlit::ChannelLevels - opacity, width);

        opacity += OpacityStep;
        fadeOut += width;
        fadeIn += width;
    }
}

void CPoemScroller::OnTimer(uint) {
    if (--scrollY == scrollEnd)
        PickNextPoem();
    Invalidate(0, false);
}

CPoemScroller::CPoemScroller() {
    colors[0] = CDSFont::TextStyle::UseGlyphColors;
    colors[1] = CDSFont::TextStyle::UseGlyphColors;
    bounds.SetOrigin(IDSImage::Point(10, 384));
    bounds.SetCorner(215, 550);
    IDSStorage* resources = dsApp->resources;
    CDSFont* face = resources->GetResourceAs<CDSFont>(GameResource::DefaultFont);
    font.Reset(face);
    style.color = CDSFont::TextStyle::UseGlyphColors;
    style.flags = CDSFont::TextStyle::Fit;
    style.SetSpacing(1, 1);
    colors[0] = TextColorKey;
    colors[1] = TextColor;
    style.colors = colors;
    try {
        int index = resources->GetCount();
        while (index--) {
            CDSStrmResInfo* entry = resources->GetEntry(index);
            if (entry->GetClassId() == CPoem::ClassId) {
                uint key = entry->GetResourceId();
                poems.Insert(resources->GetResourceAs<CPoem>(key), NULL, true);
            }
        }
    } catch (CDSException*) {
        Reset();
        throw;
    }
    RegisterEventSlot(ScrollTimer, ScrollIntervalMs, EventSlot::Periodic);
    SetEventLastFireMs(ScrollTimer, CDSApp::GetElapsedTime() + InitialDelayMs);
    PickNextPoem();
}

void* CPoemScroller::CreateObject() {
    return new CPoemScroller;
}
