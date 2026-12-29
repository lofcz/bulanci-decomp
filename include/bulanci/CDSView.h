#ifndef _C_D_S_VIEW
#define _C_D_S_VIEW

#include <globals.h>
#include "CDSChain.h"
#include "CDSRect.h"
#include "IDSInterface.h"

class IDSEventHandler;
struct CDSEventRecord {
    IDSEventHandler* target;
    ushort category;
    ushort unknown06;
    union {
        ushort message;
        struct Keyboard {
            uchar key;
            bool systemKey;
        } keyboard;
    };
    union {
        struct {
            uint first;
            uint second;
        };
        int mouse[2];
    };
};
STATIC_ASSERT(sizeof(CDSEventRecord) == 0x14);

extern CDSClassRegistry eventHandlerInterface;
extern CDSClassRegistry userDataInterface;

// The abstract event-handler base leaves vtable setup to its concrete owner
// in both its constructor (42F640) and destructor (42F690).
class __declspec(novtable) IDSEventHandler : public IDSInterface {
public:
    // !DECL 0x00402880 BEGIN
    /* 402880 */ virtual CDSClassRegistry* GetInterfaceTypeInfo();
    // !DECL 0x00402880 END
    static int handlerCount;
	// !DECL 0x0042f640 BEGIN
	/* 42F640 */ IDSEventHandler();
	// !DECL 0x0042f640 END
	// !DECL 0x0042f690 BEGIN
	/* 42F690 */ virtual ~IDSEventHandler();
	// !DECL 0x0042f690 END
protected:
    ushort eventMask;
    ushort unknown06;
public:
    ushort GetEventMask() const { return eventMask; }
    void EnableEvents(ushort mask) { eventMask |= mask; }
    void ConsumeEvent(CDSEventRecord* event) {
        event->category = 0;
        event->second = reinterpret_cast<uint>(this);
    }
    virtual void CDSView_DispatchEvent(CDSEventRecord* event) = 0;
	// !DECL 0x0042ec40 BEGIN
	/* 42EC40 */ bool SendEvent(ushort category, ushort message, uint first, uint second);
	// !DECL 0x0042ec40 END
	// !DECL 0x0042ec90 BEGIN
	/* 42EC90 */ bool DispatchEvent(CDSEventRecord* event);
	// !DECL 0x0042ec90 END
	// !DECL 0x0042ecc0 BEGIN
	/* 42ECC0 */ static bool SendEventIfPresent(IDSEventHandler* target, ushort category, ushort message, uint first, uint second);
	// !DECL 0x0042ecc0 END
	// !DECL 0x0042f590 BEGIN
	/* 42F590 */ static bool PostEventIfPresent(IDSEventHandler* target, ushort category, ushort message, uint first, uint second);
	// !DECL 0x0042f590 END
	// !DECL 0x0042f390 BEGIN
	/* 42F390 */ bool PostEvent(ushort category, ushort message, uint first, uint second);
	// !DECL 0x0042f390 END
	// !DECL 0x0042f3e0 BEGIN
	/* 42F3E0 */ bool PostEvent(CDSEventRecord* event);
	// !DECL 0x0042f3e0 END
};

// 4032D0 and 40B560 initialize the payload before writing the view's table.
class __declspec(novtable) IDSUserData : public IDSInterface {
public:
    // !DECL 0x00402890 BEGIN
    /* 402890 */ virtual CDSClassRegistry* GetInterfaceTypeInfo();
    // !DECL 0x00402890 END
protected:
    IDSUserData() : userData(0) {}
    void* userData;
};

class CDSView : public CDSChained, public IDSEventHandler, public IDSUserData {
    friend class CGaming;
    friend class IDSBitmap;
public:
    // Primary interface order follows the view table at 0x47f954.
	// !DECL 0x00403390 BEGIN
	/* 403390 */ virtual ClassRegEntry* GetObjectClassTable();
	// !DECL 0x00403390 END
	// !DECL 0x0042cea0 BEGIN
	/* 42CEA0 */ virtual ~CDSView();
	// !DECL 0x0042cea0 END
    // !DECL 0x0042c700 BEGIN
    /* 42C700 */ static void RefreshInputChainCursor();
    // !DECL 0x0042c700 END
    // !DECL 0x0042ce30 BEGIN
    /* 42CE30 */ static void* __cdecl CreateObject();
    // !DECL 0x0042ce30 END
    virtual void ReleaseObject();
    virtual CDSObject* GetOwner();
	// !DECL 0x0042c2e0 BEGIN
	/* 42C2E0 */ virtual uint GetViewDataSize();
	// !DECL 0x0042c2e0 END
	// !DECL 0x0042c320 BEGIN
	/* 42C320 */ virtual void SaveViewData(void* data);
	// !DECL 0x0042c320 END
	// !DECL 0x0042c370 BEGIN
	/* 42C370 */ virtual void LoadViewData(const void* data);
	// !DECL 0x0042c370 END
    virtual uint GetCursor(const int* point);
	// !DECL 0x004028a0 BEGIN
	/* 4028A0 */ virtual bool HitTest(const int* point);
	// !DECL 0x004028a0 END
	// !DECL 0x0042cae0 BEGIN
	/* 42CAE0 */ virtual bool AdaptDisplayRect(CDSRect* rect);
	// !DECL 0x0042cae0 END
	// !DECL 0x0042ca30 BEGIN
	/* 42CA30 */ virtual void Invalidate(const RECT* rect, bool erase);
	// !DECL 0x0042ca30 END
	// !DECL 0x0042c580 BEGIN
	/* 42C580 */ virtual void ComputeAnchoredRect(CDSRect* area, const CDSRect::Size& delta);
	// !DECL 0x0042c580 END
	// !DECL 0x0042c480 BEGIN
	/* 42C480 */ virtual void CDSView_SetRect(CDSRect* rect);
	// !DECL 0x0042c480 END
	// !DECL 0x0042c430 BEGIN
	/* 42C430 */ virtual void CDSView_GetParentBounds(CDSRect::Size& minimum, CDSRect::Size& maximum);
	// !DECL 0x0042c430 END
	// !DECL 0x0042c3e0 BEGIN
	/* 42C3E0 */ virtual bool CanLoseFocus(int reason);
	// !DECL 0x0042c3e0 END
	// !DECL 0x0042ccf0 BEGIN
	/* 42CCF0 */ virtual void Render();
	// !DECL 0x0042ccf0 END
    virtual void OnShow(uchar shown);
    virtual void OnMouseMove(const int* point);
    virtual void OnMouseEnter(const int* point);
    virtual void OnMouseLeave(const int* point);
	// !DECL 0x0042cf50 BEGIN
	/* 42CF50 */ virtual void OnMouseDown(const int* point, ushort buttons);
	// !DECL 0x0042cf50 END
    virtual void OnMouseUp(const int* point, ushort buttons);
    virtual void OnDoubleClick(const int* point, ushort buttons);
	// !DECL 0x0042c0c0 BEGIN
	/* 42C0C0 */ virtual bool CDSView_OnKeyDown(uchar key, bool systemKey);
	// !DECL 0x0042c0c0 END
	// !DECL 0x0042c0e0 BEGIN
	/* 42C0E0 */ virtual bool CDSView_OnKeyUp(uchar key, bool systemKey);
	// !DECL 0x0042c0e0 END
	// !DECL 0x0042c100 BEGIN
	/* 42C100 */ virtual bool CDSView_OnChar(uchar character);
	// !DECL 0x0042c100 END
	// !DECL 0x0042c770 BEGIN
	/* 42C770 */ virtual void CDSApp_BroadcastSyntheticEventToChildren(ushort message, uint first, uint second);
	// !DECL 0x0042c770 END
	// !DECL 0x0042c7d0 BEGIN
	/* 42C7D0 */ virtual void CDSApp_RouteSyntheticCloseEvent(ushort message, uint first, uint second);
	// !DECL 0x0042c7d0 END
	// !DECL 0x00438f80 BEGIN
	/* 438F80 */ virtual void OnEvent(ushort message, uint first, uint second);
	// !DECL 0x00438f80 END
protected:
    enum ViewOptions { Focusable = 1, CenterHorizontally = 4, CenterVertically = 8 };
    enum ViewFlags {
        Visible = 1, Focused = 2, Disabled = 4, MouseOver = 8, Modal = 0x10,
        Attached = 0x40, Active = 0x80
    };
public:
    CDSView* GetFirstChild() { return static_cast<CDSView*>(children.GetFirst()); }
    CDSView* nextSibling() {
        if (parent) {
            CDSChain& siblings = parent->children;
            return static_cast<CDSView*>(siblings.GetNext(this));
        }
        return 0;
    }
    CDSView* previousSibling() {
        if (parent) {
            CDSChain& siblings = parent->children;
            return static_cast<CDSView*>(siblings.GetPrevious(this));
        }
        return 0;
    }

protected:
    static CDSView* mouseCapture;
    CDSRect bounds;
    CDSRect screenBounds;
    uint field40;
    ushort viewFlags;
    ushort options;
    ushort anchors;
    ushort modalResult;
    CDSView* parent;
    CDSView* focusedChild;
    CDSChain children;

private:
    // !DECL 0x0042c540 BEGIN
    /* 42C540 */ void AdjustAnchoredEdge(long& edge, int extent, int delta);
    // !DECL 0x0042c540 END

public:
    bool IsVisible() const { return (viewFlags & Visible) != 0; }
    bool IsModal() const { return (viewFlags & Modal) != 0; }
    const CDSRect& GetBounds() const { return bounds; }
    int Width() const { return bounds.right - bounds.left; }
    int Height() const { return bounds.bottom - bounds.top; }
    ushort GetFlags() const { return viewFlags; }
    bool MissingFlags(ushort mask) const { return (static_cast<ushort>(~viewFlags) & mask) != 0; }
    void EnableOptions(ushort mask) { options |= mask; }
    CDSView* GetParent() const { return parent; }
	// !DECL 0x004032d0 BEGIN
	/* 4032D0 */ CDSView();
	// !DECL 0x004032d0 END
	// !DECL 0x0040b560 BEGIN
	/* 40B560 */ explicit CDSView(const RECT& bounds);
	// !DECL 0x0040b560 END
	// !DECL 0x0042c230 BEGIN
	/* 42C230 */ bool ReleaseKeyboardFocus();
	// !DECL 0x0042c230 END
	// !DECL 0x0042c860 BEGIN
	/* 42C860 */ void ClaimModalFocusOnPress();
	// !DECL 0x0042c860 END
	// !DECL 0x0042c8e0 BEGIN
	/* 42C8E0 */ bool AcquireKeyboardFocus();
	// !DECL 0x0042c8e0 END
	// !DECL 0x0042c660 BEGIN
	/* 42C660 */ CDSView* FindNextFocusable(bool forward);
	// !DECL 0x0042c660 END
	// !DECL 0x0042c6c0 BEGIN
	/* 42C6C0 */ void ClearAllChildren();
	// !DECL 0x0042c6c0 END
	// !DECL 0x0042c160 BEGIN
	/* 42C160 */ void MoveAfter(CDSView* anchor);
	// !DECL 0x0042c160 END
	// !DECL 0x0042c190 BEGIN
	/* 42C190 */ void MoveBefore(CDSView* anchor);
	// !DECL 0x0042c190 END
	// !DECL 0x0042cbb0 BEGIN
	/* 42CBB0 */ void GrowBy(int dx, int dy);
	// !DECL 0x0042cbb0 END
	// !DECL 0x0042cbf0 BEGIN
	/* 42CBF0 */ void SetSize(int width, int height);
	// !DECL 0x0042cbf0 END
	// !DECL 0x0042cc30 BEGIN
	/* 42CC30 */ void OffsetRectAndAdapt(int dx, int dy);
	// !DECL 0x0042cc30 END
	// !DECL 0x0042c290 BEGIN
	/* 42C290 */ void SetActive(bool active);
	// !DECL 0x0042c290 END
	// !DECL 0x0042c880 BEGIN
	/* 42C880 */ void UpdateInputChainOnMouseMove();
	// !DECL 0x0042c880 END
	// !DECL 0x0042c960 BEGIN
	/* 42C960 */ void UpdateFocusOnShow();
	// !DECL 0x0042c960 END
	// !DECL 0x0042c9f0 BEGIN
	/* 42C9F0 */ bool CDSView_EnableWidget();
	// !DECL 0x0042c9f0 END
	// !DECL 0x0042beb0 BEGIN
	/* 42BEB0 */ void ResetViewState();
	// !DECL 0x0042beb0 END
	// !DECL 0x0042bed0 BEGIN
	/* 42BED0 */ void SetAttached(bool attached);
	// !DECL 0x0042bed0 END
	// !DECL 0x0042cc80 BEGIN
	/* 42CC80 */ void SetPosition(int x, int y);
	// !DECL 0x0042cc80 END
	// !DECL 0x0042d040 BEGIN
	/* 42D040 */ void Hide();
	// !DECL 0x0042d040 END
	// !DECL 0x0042bf40 BEGIN
	/* 42BF40 */ void UpdateScreenCoordinates(bool recursive);
	// !DECL 0x0042bf40 END
	// !DECL 0x004034a0 BEGIN
	/* 4034A0 */ // Compiler-generated ReleaseObject adjustment for IDSEventHandler.
	// !DECL 0x004034a0 END
	// !DECL 0x00423db0 BEGIN
	/* 423DB0 */ // Compiler-generated ReleaseObject adjustment for IDSUserData.
	// !DECL 0x00423db0 END
	// !DECL 0x0042c040 BEGIN
	/* 42C040 */ virtual void CDSView_DispatchEvent(CDSEventRecord* event);
	// !DECL 0x0042c040 END

	// !DECL 0x0042bfc0 BEGIN
	/* 42BFC0 */ void AddChildInternal(CDSView* child, CDSView* anchor);
	// !DECL 0x0042bfc0 END
	// !DECL 0x0042c000 BEGIN
	/* 42C000 */ void DetachChildInternal(CDSView* child);
	// !DECL 0x0042c000 END
	// !DECL 0x0042d160 BEGIN
	/* 42D160 */ void DetachChild(CDSView* child);
	// !DECL 0x0042d160 END
	// !DECL 0x0042c3c0 BEGIN
	/* 42C3C0 */ void EndModal(ushort result);
	// !DECL 0x0042c3c0 END
	// !DECL 0x0042c990 BEGIN
	/* 42C990 */ void Show();
	// !DECL 0x0042c990 END
	// !DECL 0x0042d0b0 BEGIN
	/* 42D0B0 */ void CDSView_AddChild(CDSView* child, CDSView* anchor);
	// !DECL 0x0042d0b0 END

	// !DECL 0x0042c120 BEGIN
	/* 42C120 */ void EnterInputChain(const int* point);
	// !DECL 0x0042c120 END
	// !DECL 0x0042c140 BEGIN
	/* 42C140 */ void LeaveInputChain(const int* point);
	// !DECL 0x0042c140 END
	// !DECL 0x0042c1c0 BEGIN
	/* 42C1C0 */ CDSView* ResolveInputChainFromHitTest(const int* point);
	// !DECL 0x0042c1c0 END
	// !DECL 0x0042c7f0 BEGIN
	/* 42C7F0 */ void SetInputChainHead();
	// !DECL 0x0042c7f0 END
	// !DECL 0x0042cf60 BEGIN
	/* 42CF60 */ void CDSView_OnMouseUpModalInputRefresh();
	// !DECL 0x0042cf60 END
	// !DECL 0x0042cfa0 BEGIN
	/* 42CFA0 */ void CDSView_RefreshModalFocusFromChildren();
	// !DECL 0x0042cfa0 END
	// !DECL 0x0042cff0 BEGIN
	/* 42CFF0 */ void CDSView_TeardownModalFocusChain();
	// !DECL 0x0042cff0 END
	// !DECL 0x0042d080 BEGIN
	/* 42D080 */ bool CDSView_DisableWidget();
	// !DECL 0x0042d080 END
	// !DECL 0x0042d1a0 BEGIN
	/* 42D1A0 */ ushort CDSView_DoModal(void* owner);
	// !DECL 0x0042d1a0 END
};
STATIC_ASSERT(sizeof(CDSView) == 0x68);

inline CDSView::CDSView() : bounds(0, 0, 0, 0), screenBounds(0, 0, 0, 0) {
    ResetViewState();
}

inline CDSView::CDSView(const RECT& area) : bounds(area), screenBounds(0, 0, 0, 0) {
    ResetViewState();
}

#endif
