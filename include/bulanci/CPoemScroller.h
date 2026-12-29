#pragma once

#include "CControls.h"
#include "CDSHeapBuffer.h"
#include "CDSRasterBlit.h"

class CPoem;

class CPoemScroller : public CDSView, public IDSUpdated {
    static CDSInterfaceLink updatedLink;

    enum { ScrollTimer = 0, ScrollIntervalMs = 120, InitialDelayMs = 3000 };
    enum { TopFade, BottomFade, FadeCount };
    enum { FadeHeight = 40, OpacityStep = CDSRasterBlit::ChannelLevels / FadeHeight };
    enum { TextColorKey = 0, TextColor = 0xb0b0b0 };

    CDynPtrArray poems;
    int poemIndex;
    CStaticText::TextStyle style;
    CStaticText::FontReference font;
    int scrollY, scrollEnd;
    CDSImage::RasterRef textImage;
    CDSImage fadeStrip;
    CDSHeapBuffer masks[FadeCount];
    uint colors[2];

    CPoem* PoemAt(int index) const { return poems.Get<CPoem>(index); }
public:
    enum { ClassId = 0x7fc };
    static ClassRegEntry classInfo;
    virtual CDSObject* GetOwner();
    virtual void ReleaseObject();
    virtual void Render();
    void Reset();

    virtual ~CPoemScroller();
    virtual ClassRegEntry* GetObjectClassTable();
    void PickNextPoem();
    virtual void OnTimer(uint index);
    CPoemScroller();
    static void* CreateObject();
};

STATIC_ASSERT(sizeof(CPoemScroller) == 0x128);
