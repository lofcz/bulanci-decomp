#ifndef _C_SCROLLER
#define _C_SCROLLER

#include "CScrollBar.h"

class CScroller : public CDSView, public IDSUpdated {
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

    virtual CDSObject* GetOwner();
    virtual void ReleaseObject();
    // !DECL 0x00403120 BEGIN
    virtual void OnTimer(uint index);
    // !DECL 0x00403120 END
    // !DECL 0x004033d0 BEGIN
    CScroller();
    // !DECL 0x004033d0 END
    // !DECL 0x00403470 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x00403470 END
    // !DECL 0x00403480 BEGIN
    // !DECL 0x00403480 END
    // !DECL 0x00403490 BEGIN
    // !DECL 0x00403490 END
    // !DECL 0x004034b0 BEGIN
    // !DECL 0x004034b0 END
    // !DECL 0x004034c0 BEGIN
    // !DECL 0x004034c0 END
    // !DECL 0x004034e0 BEGIN
    // !DECL 0x004034e0 END
    // !DECL 0x004040c0 BEGIN
    void ResetScrollSchedulerSlot();
    // !DECL 0x004040c0 END
    // !DECL 0x00404100 BEGIN
    int GetScrollbarThickness();
    // !DECL 0x00404100 END
    // !DECL 0x00404180 BEGIN
    void GetContentRect(CDSRect* rect);
    // !DECL 0x00404180 END
    // !DECL 0x00404110 BEGIN
    virtual void OnEvent(ushort eventId, uint sender, uint data);
    // !DECL 0x00404110 END
    // !DECL 0x00404be0 BEGIN
    static void* __cdecl CreateObject();
    // !DECL 0x00404be0 END
    // !DECL 0x00404de0 BEGIN
    // !DECL 0x00404de0 END
    // !DECL 0x004057c0 BEGIN
    virtual void Render();
    // !DECL 0x004057c0 END
    virtual void RenderContent(const RECT&) {}
    // !DECL 0x00405930 BEGIN
    virtual bool CDSView_OnKeyDown(uchar key, bool systemKey);
    // !DECL 0x00405930 END
    // !DECL 0x00405af0 BEGIN
    virtual void CDSView_SetRect(CDSRect* rect);
    // !DECL 0x00405af0 END
    // !DECL 0x00406cc0 BEGIN
    virtual bool CDSView_OnKeyUp(uchar key, bool systemKey);
    // !DECL 0x00406cc0 END
    // !DECL 0x004089c0 BEGIN
    explicit CScroller(ViewRect bounds);
    // !DECL 0x004089c0 END
    // !DECL 0x004229a0 BEGIN
    // !DECL 0x004229a0 END
    // !DECL 0x00402e20 BEGIN
    // !DECL 0x00402e20 END

protected:
    // !DECL 0x00405970 BEGIN
    void UpdateScrollbars(const RECT& area);
    // !DECL 0x00405970 END
};
STATIC_ASSERT(sizeof(CScroller) == 0x9c);

#endif
