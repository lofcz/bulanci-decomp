#pragma once

#include "CScrollBar.h"

class CScroller : public CDSView, public IDSUpdated {
    static CDSInterfaceLink updatedLink;

protected:
    enum { FrameWidth = 3, FrameInset = 2 * FrameWidth, InitialBarSize = 10 };
    enum { ScrollTimer = 0, ScrollDelayMs = 200 };

    CDSImage::Point scroll;
    CDSImage::Point extent;
    CScrollBar* horizontal;
    CScrollBar* vertical;
    int pendingScrolls;
public:
    enum { ClassId = 0x7db };
    static ClassRegEntry classInfo;

    virtual CDSObject* GetOwner();
    virtual void ReleaseObject();
    virtual void OnTimer(uint index);
    CScroller();
    virtual ClassRegEntry* GetObjectClassTable();
    void ResetScrollSchedulerSlot();
    int GetScrollbarThickness();
    void GetContentRect(CDSRect* rect);
    virtual void OnEvent(ushort eventId, uint sender, uint data);
    static void* __cdecl CreateObject();
    virtual void Render();
    virtual void RenderContent(const RECT&) {}
    virtual bool OnKeyDown(uchar key, bool systemKey);
    virtual void SetBounds(CDSRect* rect);
    virtual bool OnKeyUp(uchar key, bool systemKey);
    explicit CScroller(ViewRect bounds);
protected:
    void UpdateScrollbars(const RECT& area);
};
STATIC_ASSERT(sizeof(CScroller) == 0x9c);
