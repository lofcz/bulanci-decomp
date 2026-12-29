#ifndef BULANCI_CDSVIEW_H
#define BULANCI_CDSVIEW_H

#include <globals.h>
#include "CDSChain.h"
#include "CDSRect.h"
#include "IDSInterface.h"

class IDSEventHandler;
struct CDSEventRecord {
    enum Category {
        KeyDown = 1, KeyUp = 2, Character = 4,
        MouseMove = 8, MouseDown = 0x10, MouseUp = 0x20, DoubleClick = 0x40,
        Command = 0x100, Notify = 0x200, Broadcast = 0x400,
        KeyboardEvents = KeyDown | KeyUp | Character,
        MouseEvents = MouseMove | MouseDown | MouseUp | DoubleClick,
        AllEvents = KeyboardEvents | MouseEvents | Command | Notify | Broadcast
    };
    enum CommandId {
        CloseMask = 0x8000, Accept = 0x8002, Cancel = 0x8003, Quit = 0x8004
    };
    enum Notification {
        FocusGained = 2, FocusLost = 3, ValidateFocus = 4,
        DefaultAction = 6, ScrollChanged = 7, AppActivated = 8, AppDeactivated = 9
    };

    struct Keyboard {
        uchar key;
        bool systemKey;
    };

    IDSEventHandler* target;
    ushort category;
    union {
        struct {
            ushort message;
            uint first;
            uint second;
        };
        Keyboard keyboard;
        struct {
            ushort buttons;
            int mouse[2];
        };
    };

    CDSEventRecord() : first(0), second(0) {}
    CDSEventRecord& operator=(const CDSEventRecord& event) {
        target = event.target;
        category = event.category;
        message = event.message;
        first = event.first;
        second = event.second;
        keyboard.key = event.keyboard.key;
        keyboard.systemKey = event.keyboard.systemKey;
        buttons = event.buttons;
        mouse[0] = event.mouse[0];
        mouse[1] = event.mouse[1];
        return *this;
    }
};
STATIC_ASSERT(sizeof(CDSEventRecord) == 0x14);

extern CDSClassRegistry eventHandlerInterface;
extern CDSClassRegistry userDataInterface;

class __declspec(novtable) IDSEventHandler : public IDSInterface {
public:
    enum { InterfaceId = 4 };

    // !DECL 0x00402880 BEGIN
    virtual CDSClassRegistry* GetInterfaceTypeInfo();
    // !DECL 0x00402880 END
    static int handlerCount;
    // !DECL 0x0042f640 BEGIN
    IDSEventHandler();
    // !DECL 0x0042f640 END
    // !DECL 0x0042f690 BEGIN
    virtual ~IDSEventHandler();
    // !DECL 0x0042f690 END
protected:
    ushort eventMask;
public:
    ushort GetEventMask() const { return eventMask; }
    void EnableEvents(ushort mask) { eventMask |= mask; }
    void ConsumeEvent(CDSEventRecord* event) {
        event->category = 0;
        event->second = reinterpret_cast<uint>(this);
    }
    virtual void CDSView_DispatchEvent(CDSEventRecord* event) = 0;
    // !DECL 0x0042ec40 BEGIN
    bool SendEvent(ushort category, ushort message, uint first, uint second);
    // !DECL 0x0042ec40 END
    // !DECL 0x0042ec90 BEGIN
    bool DispatchEvent(CDSEventRecord* event);
    // !DECL 0x0042ec90 END
    // !DECL 0x0042ecc0 BEGIN
    static bool SendEventIfPresent(IDSEventHandler* target, ushort category, ushort message, uint first, uint second);
    // !DECL 0x0042ecc0 END
    // !DECL 0x0042f590 BEGIN
    static bool PostEventIfPresent(IDSEventHandler* target, ushort category, ushort message, uint first, uint second);
    // !DECL 0x0042f590 END
    // !DECL 0x0042f390 BEGIN
    bool PostEvent(ushort category, ushort message, uint first, uint second);
    // !DECL 0x0042f390 END
    // !DECL 0x0042f3e0 BEGIN
    bool PostEvent(CDSEventRecord* event);
    // !DECL 0x0042f3e0 END
};

class __declspec(novtable) IDSUserData : public IDSInterface {
public:
    enum { InterfaceId = 17 };

    // !DECL 0x00402890 BEGIN
    virtual CDSClassRegistry* GetInterfaceTypeInfo();
    // !DECL 0x00402890 END
protected:
    IDSUserData() : userData(0) {}
    void* userData;
};

class CDSView : public CDSChained, public IDSEventHandler, public IDSUserData {
    friend class CGaming;
    friend class IDSBitmap;
public:
    enum { ClassId = 0x17 };

    // !DECL 0x00403390 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x00403390 END
    // !DECL 0x0042cea0 BEGIN
    virtual ~CDSView();
    // !DECL 0x0042cea0 END
    // !DECL 0x0042c700 BEGIN
    static void RefreshInputChainCursor();
    // !DECL 0x0042c700 END
    // !DECL 0x0042ce30 BEGIN
    static void* __cdecl CreateObject();
    // !DECL 0x0042ce30 END
    virtual void ReleaseObject();
    virtual CDSObject* GetOwner();
    // !DECL 0x0042c2e0 BEGIN
    virtual uint GetViewDataSize();
    // !DECL 0x0042c2e0 END
    // !DECL 0x0042c320 BEGIN
    virtual void SaveViewData(void* data);
    // !DECL 0x0042c320 END
    // !DECL 0x0042c370 BEGIN
    virtual void LoadViewData(const void* data);
    // !DECL 0x0042c370 END
    virtual uint GetCursor(const int* point);
    // !DECL 0x004028a0 BEGIN
    virtual bool HitTest(const int* point);
    // !DECL 0x004028a0 END
    // !DECL 0x0042cae0 BEGIN
    virtual bool AdaptDisplayRect(CDSRect* rect);
    // !DECL 0x0042cae0 END
    // !DECL 0x0042ca30 BEGIN
    virtual void Invalidate(const RECT* rect, bool erase);
    // !DECL 0x0042ca30 END
    // !DECL 0x0042c580 BEGIN
    virtual void ComputeAnchoredRect(CDSRect* area, const CDSRect::Size& delta);
    // !DECL 0x0042c580 END
    // !DECL 0x0042c480 BEGIN
    virtual void CDSView_SetRect(CDSRect* rect);
    // !DECL 0x0042c480 END
    // !DECL 0x0042c430 BEGIN
    virtual void CDSView_GetParentBounds(CDSRect::Size& minimum, CDSRect::Size& maximum);
    // !DECL 0x0042c430 END
    // !DECL 0x0042c3e0 BEGIN
    virtual bool CanLoseFocus(int reason);
    // !DECL 0x0042c3e0 END
    // !DECL 0x0042ccf0 BEGIN
    virtual void Render();
    // !DECL 0x0042ccf0 END
    virtual void OnShow(uchar shown);
    virtual void OnMouseMove(const int* point);
    virtual void OnMouseEnter(const int* point);
    virtual void OnMouseLeave(const int* point);
    // !DECL 0x0042cf50 BEGIN
    virtual void OnMouseDown(const int* point, ushort buttons);
    // !DECL 0x0042cf50 END
    virtual void OnMouseUp(const int* point, ushort buttons);
    virtual void OnDoubleClick(const int* point, ushort buttons);
    // !DECL 0x0042c0c0 BEGIN
    virtual bool CDSView_OnKeyDown(uchar key, bool systemKey);
    // !DECL 0x0042c0c0 END
    // !DECL 0x0042c0e0 BEGIN
    virtual bool CDSView_OnKeyUp(uchar key, bool systemKey);
    // !DECL 0x0042c0e0 END
    // !DECL 0x0042c100 BEGIN
    virtual bool CDSView_OnChar(uchar character);
    // !DECL 0x0042c100 END
    // !DECL 0x0042c770 BEGIN
    virtual void CDSApp_BroadcastSyntheticEventToChildren(ushort message, uint first, uint second);
    // !DECL 0x0042c770 END
    // !DECL 0x0042c7d0 BEGIN
    virtual void CDSApp_RouteSyntheticCloseEvent(ushort message, uint first, uint second);
    // !DECL 0x0042c7d0 END
    // !DECL 0x00438f80 BEGIN
    virtual void OnEvent(ushort message, uint first, uint second);
    // !DECL 0x00438f80 END

    enum ViewOptions {
        Focusable = 1, CenterHorizontally = 4, CenterVertically = 8,
        CustomCursor = 0x10, ValidateOnExit = 0x40
    };
    enum ViewFlags {
        Visible = 1, Focused = 2, Disabled = 4, MouseOver = 8, Modal = 0x10,
        Attached = 0x40, Active = 0x80
    };
    enum AnchorFlags {
        AdjustLeft = 1, AdjustTop = 2, AdjustRight = 4, AdjustBottom = 8,
        Proportional = 0x10
    };

    CDSView* GetFirstChild() { return static_cast<CDSView*>(children.GetFirst()); }
    CDSView* GetLastChild() { return static_cast<CDSView*>(children.GetLast()); }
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
    uint reserved;
    ushort viewFlags;
    ushort options;
    ushort anchors;
    ushort modalResult;
    CDSView* parent;
    CDSView* focusedChild;
    CDSChain children;

private:
    struct SizeLimits {
        CDSRect::Size minimum, maximum;
        SizeLimits() {
            minimum.width = 0;
            minimum.height = 0;
            maximum.width = 0;
            maximum.height = 0;
        }
    };
    void ClampToParent(CDSRect& area) {
        SizeLimits limits;
        CDSView_GetParentBounds(limits.minimum, limits.maximum);
        area.ClampSize(limits.minimum, limits.maximum);
    }

    // !DECL 0x0042c540 BEGIN
    void AdjustAnchoredEdge(long& edge, int extent, int delta);
    // !DECL 0x0042c540 END

public:
    bool IsVisible() const { return (viewFlags & Visible) != 0; }
    bool IsAttached() const { return (viewFlags & Attached) != 0; }
    bool IsModal() const { return (viewFlags & Modal) != 0; }
    const CDSRect& GetBounds() const { return bounds; }
    int Width() const { return bounds.right - bounds.left; }
    int Height() const { return bounds.bottom - bounds.top; }
    ushort GetFlags() const { return viewFlags; }
    bool MissingFlags(ushort mask) const { return (static_cast<ushort>(~viewFlags) & mask) != 0; }
    void EnableOptions(ushort mask) { options |= mask; }
    CDSView* GetParent() const { return parent; }
    // !DECL 0x004032d0 BEGIN
    CDSView() : bounds(0, 0, 0, 0), screenBounds(0, 0, 0, 0) {
        ResetViewState();
    }
    // !DECL 0x004032d0 END
    // !DECL 0x0040b560 BEGIN
    explicit CDSView(const RECT& area) : bounds(area), screenBounds(0, 0, 0, 0) {
        ResetViewState();
    }
    // !DECL 0x0040b560 END
    // !DECL 0x0042c230 BEGIN
    bool ReleaseKeyboardFocus();
    // !DECL 0x0042c230 END
    // !DECL 0x0042c860 BEGIN
    void ClaimModalFocusOnPress();
    // !DECL 0x0042c860 END
    // !DECL 0x0042c8e0 BEGIN
    bool AcquireKeyboardFocus();
    // !DECL 0x0042c8e0 END
    // !DECL 0x0042c660 BEGIN
    CDSView* FindNextFocusable(bool forward);
    // !DECL 0x0042c660 END
    // !DECL 0x0042c6c0 BEGIN
    void ClearAllChildren();
    // !DECL 0x0042c6c0 END
    // !DECL 0x0042c160 BEGIN
    void MoveAfter(CDSView* anchor);
    // !DECL 0x0042c160 END
    // !DECL 0x0042c190 BEGIN
    void MoveBefore(CDSView* anchor);
    // !DECL 0x0042c190 END
    // !DECL 0x0042cbb0 BEGIN
    void GrowBy(int dx, int dy);
    // !DECL 0x0042cbb0 END
    // !DECL 0x0042cbf0 BEGIN
    void SetSize(int width, int height);
    // !DECL 0x0042cbf0 END
    // !DECL 0x0042cc30 BEGIN
    void OffsetRectAndAdapt(int dx, int dy);
    // !DECL 0x0042cc30 END
    // !DECL 0x0042c290 BEGIN
    void SetActive(bool active);
    // !DECL 0x0042c290 END
    // !DECL 0x0042c880 BEGIN
    void UpdateInputChainOnMouseMove();
    // !DECL 0x0042c880 END
    // !DECL 0x0042c960 BEGIN
    void UpdateFocusOnShow();
    // !DECL 0x0042c960 END
    // !DECL 0x0042c9f0 BEGIN
    bool CDSView_EnableWidget();
    // !DECL 0x0042c9f0 END
    // !DECL 0x0042beb0 BEGIN
    void ResetViewState();
    // !DECL 0x0042beb0 END
    // !DECL 0x0042bed0 BEGIN
    void SetAttached(bool attached);
    // !DECL 0x0042bed0 END
    // !DECL 0x0042cc80 BEGIN
    void SetPosition(int x, int y);
    // !DECL 0x0042cc80 END
    // !DECL 0x0042d040 BEGIN
    void Hide();
    // !DECL 0x0042d040 END
    // !DECL 0x0042bf40 BEGIN
    void UpdateScreenCoordinates(bool recursive);
    // !DECL 0x0042bf40 END
    // !DECL 0x004034a0 BEGIN
    // !DECL 0x004034a0 END
    // !DECL 0x00423db0 BEGIN
    // !DECL 0x00423db0 END
    // !DECL 0x0042c040 BEGIN
    virtual void CDSView_DispatchEvent(CDSEventRecord* event);
    // !DECL 0x0042c040 END

    // !DECL 0x0042bfc0 BEGIN
    void AddChildInternal(CDSView* child, CDSView* anchor);
    // !DECL 0x0042bfc0 END
    // !DECL 0x0042c000 BEGIN
    void DetachChildInternal(CDSView* child);
    // !DECL 0x0042c000 END
    // !DECL 0x0042d160 BEGIN
    void DetachChild(CDSView* child);
    // !DECL 0x0042d160 END
    // !DECL 0x0042c3c0 BEGIN
    void EndModal(ushort result);
    // !DECL 0x0042c3c0 END
    // !DECL 0x0042c990 BEGIN
    void Show();
    // !DECL 0x0042c990 END
    // !DECL 0x0042d0b0 BEGIN
    void CDSView_AddChild(CDSView* child, CDSView* anchor);
    // !DECL 0x0042d0b0 END

    // !DECL 0x0042c120 BEGIN
    void EnterInputChain(const int* point);
    // !DECL 0x0042c120 END
    // !DECL 0x0042c140 BEGIN
    void LeaveInputChain(const int* point);
    // !DECL 0x0042c140 END
    // !DECL 0x0042c1c0 BEGIN
    CDSView* ResolveInputChainFromHitTest(const int* point);
    // !DECL 0x0042c1c0 END
    // !DECL 0x0042c7f0 BEGIN
    void SetInputChainHead();
    // !DECL 0x0042c7f0 END
    // !DECL 0x0042cf60 BEGIN
    void CDSView_OnMouseUpModalInputRefresh();
    // !DECL 0x0042cf60 END
    // !DECL 0x0042cfa0 BEGIN
    void CDSView_RefreshModalFocusFromChildren();
    // !DECL 0x0042cfa0 END
    // !DECL 0x0042cff0 BEGIN
    void CDSView_TeardownModalFocusChain();
    // !DECL 0x0042cff0 END
    // !DECL 0x0042d080 BEGIN
    bool CDSView_DisableWidget();
    // !DECL 0x0042d080 END
    // !DECL 0x0042d1a0 BEGIN
    ushort CDSView_DoModal(void* owner);
    // !DECL 0x0042d1a0 END
};
STATIC_ASSERT(sizeof(CDSView) == 0x68);

#endif
