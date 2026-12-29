#ifndef _C_POEM_SCROLLER
#define _C_POEM_SCROLLER

#include "CControls.h"
#include "CDSHeapBuffer.h"

class CPoemScroller : public CDSView, public IDSUpdated {
    enum { ScrollTimer = 0, ScrollIntervalMs = 120, InitialDelayMs = 3000 };
    enum { TopFade, BottomFade, FadeCount };
    enum { FadeHeight = 40, OpacityLevels = 256, OpacityStep = OpacityLevels / FadeHeight };

    CDynPtrArray poems;
    int poemIndex;
    CStaticText::TextStyle style;
    CStaticText::FontReference font;
    int scrollY, scrollEnd;
    CDSImage::RasterRef textImage;
    CDSImage fadeStrip;
    CDSHeapBuffer masks[FadeCount];
    uint colors[2];

    CPoem* PoemAt(int index) const { return static_cast<CPoem*>(poems.entries[index]); }

public:
    enum { ClassId = 0x7fc };
    virtual CDSObject* GetOwner();
    virtual void ReleaseObject();
    // !DECL 0x004240f0 BEGIN
    virtual void Render();
    // !DECL 0x004240f0 END
    // !DECL 0x00425060 BEGIN
    void Reset();
    // !DECL 0x00425060 END

    // !DECL 0x00425ca0 BEGIN
    virtual ~CPoemScroller();
    // !DECL 0x00425ca0 END
    // !DECL 0x00425da0 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x00425da0 END
    // !DECL 0x00425db0 BEGIN
    // !DECL 0x00425db0 END
    // !DECL 0x00425dc0 BEGIN
    // !DECL 0x00425dc0 END
    // !DECL 0x00425dd0 BEGIN
    // !DECL 0x00425dd0 END
    // !DECL 0x00425de0 BEGIN
    // !DECL 0x00425de0 END
    // !DECL 0x00425df0 BEGIN
    void PickNextPoem();
    // !DECL 0x00425df0 END
    // !DECL 0x00426030 BEGIN
    virtual void OnTimer(uint index);
    // !DECL 0x00426030 END
    // !DECL 0x004262c0 BEGIN
    CPoemScroller();
    // !DECL 0x004262c0 END
    // !DECL 0x004264c5 BEGIN
    // !DECL 0x004264c5 END
    // !DECL 0x004264e0 BEGIN
    // !DECL 0x004264e0 END
    // !DECL 0x00426570 BEGIN
    static void* CreateObject();
    // !DECL 0x00426570 END
};

STATIC_ASSERT(sizeof(CPoemScroller) == 0x128);

#endif
