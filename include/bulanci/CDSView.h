#pragma once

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

    virtual CDSClassRegistry* GetInterfaceTypeInfo();
    static int handlerCount;
    IDSEventHandler();
    virtual ~IDSEventHandler();
protected:
    ushort eventMask;
public:
    int AcceptsEvent(ushort category) const { return eventMask & category; }
    void EnableEvents(ushort mask) { eventMask |= mask; }
    void ConsumeEvent(CDSEventRecord* event) {
        event->category = 0;
        event->second = reinterpret_cast<uint>(this);
    }
    virtual void CDSView_DispatchEvent(CDSEventRecord* event) = 0;
    bool SendEvent(ushort category, ushort message, uint first, uint second);
    bool DispatchEvent(CDSEventRecord* event);
    static bool SendEventIfPresent(IDSEventHandler* target, ushort category, ushort message, uint first, uint second);
    static bool PostEventIfPresent(IDSEventHandler* target, ushort category, ushort message, uint first, uint second);
    bool PostEvent(ushort category, ushort message, uint first, uint second);
    bool PostEvent(CDSEventRecord* event);
};

class __declspec(novtable) IDSUserData : public IDSInterface {
public:
    enum { InterfaceId = 17 };

    virtual CDSClassRegistry* GetInterfaceTypeInfo();
protected:
    IDSUserData() : userData(0) {}
    void* userData;
};

class CDSView : public CDSChained, public IDSEventHandler, public IDSUserData {
    friend class CGaming;
    friend class IDSBitmap;
public:
    enum { ClassId = 0x17 };

    virtual ClassRegEntry* GetObjectClassTable();
    virtual ~CDSView();
    static void RefreshInputChainCursor();
    static void* __cdecl CreateObject();
    virtual void ReleaseObject();
    virtual CDSObject* GetOwner();
    virtual uint GetViewDataSize();
    virtual void SaveViewData(void* data);
    virtual void LoadViewData(const void* data);
    virtual uint GetCursor(const int* point);
    virtual bool HitTest(const int* point);
    virtual bool AdaptDisplayRect(CDSRect* rect);
    virtual void Invalidate(const RECT* rect, bool erase);
    virtual void ComputeAnchoredRect(CDSRect* area, const CDSRect::Size& delta);
    virtual void CDSView_SetRect(CDSRect* rect);
    virtual void CDSView_GetParentBounds(CDSRect::Size& minimum, CDSRect::Size& maximum);
    virtual bool CanLoseFocus(int reason);
    virtual void Render();
    virtual void OnShow(uchar shown);
    virtual void OnMouseMove(const int* point);
    virtual void OnMouseEnter(const int* point);
    virtual void OnMouseLeave(const int* point);
    virtual void OnMouseDown(const int* point, ushort buttons);
    virtual void OnMouseUp(const int* point, ushort buttons);
    virtual void OnDoubleClick(const int* point, ushort buttons);
    virtual bool CDSView_OnKeyDown(uchar key, bool systemKey);
    virtual bool CDSView_OnKeyUp(uchar key, bool systemKey);
    virtual bool CDSView_OnChar(uchar character);
    virtual void CDSApp_BroadcastSyntheticEventToChildren(ushort message, uint first, uint second);
    virtual void CDSApp_RouteSyntheticCloseEvent(ushort message, uint first, uint second);
    virtual void OnEvent(ushort message, uint first, uint second);

    enum ViewOptions {
        Focusable = 1, Application = 2, CenterHorizontally = 4, CenterVertically = 8,
        CustomCursor = 0x10, Menu = 0x20, ValidateOnExit = 0x40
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

    void AdjustAnchoredEdge(long& edge, int extent, int delta);
public:
    bool IsVisible() const { return (viewFlags & Visible) != 0; }
    const CDSRect& GetBounds() const { return bounds; }
    int Width() const { return bounds.right - bounds.left; }
    int Height() const { return bounds.bottom - bounds.top; }
    ushort GetFlags() const { return viewFlags; }
    bool MissingFlags(ushort mask) const { return (static_cast<ushort>(~viewFlags) & mask) != 0; }
    void EnableOptions(ushort mask) { options |= mask; }
    void SetAnchors(ushort flags) { anchors = flags; }
    CDSView* GetParent() const { return parent; }
    CDSView() : bounds(0, 0, 0, 0), screenBounds(0, 0, 0, 0) {
        ResetViewState();
    }
    explicit CDSView(const RECT& area) : bounds(area), screenBounds(0, 0, 0, 0) {
        ResetViewState();
    }
    bool ReleaseKeyboardFocus();
    void ClaimModalFocusOnPress();
    bool AcquireKeyboardFocus();
    CDSView* FindNextFocusable(bool forward);
    void ClearAllChildren();
    void MoveAfter(CDSView* anchor);
    void MoveBefore(CDSView* anchor);
    void GrowBy(int dx, int dy);
    void SetSize(int width, int height);
    void OffsetRectAndAdapt(int dx, int dy);
    void SetActive(bool active);
    void UpdateInputChainOnMouseMove();
    void UpdateFocusOnShow();
    bool CDSView_EnableWidget();
    void ResetViewState();
    void SetAttached(bool attached);
    void SetPosition(int x, int y);
    void Hide();
    void UpdateScreenCoordinates(bool recursive);
    virtual void CDSView_DispatchEvent(CDSEventRecord* event);
    bool SendControlEvent(ushort category, ushort message) {
        return SendEventIfPresent(parent, category, message, reinterpret_cast<uint>(this), 0);
    }
    static CDSView* EventSender(uint address) {
        return reinterpret_cast<CDSView*>(address);
    }

    void AddChildInternal(CDSView* child, CDSView* anchor);
    void DetachChildInternal(CDSView* child);
    void DetachChild(CDSView* child);
    void EndModal(ushort result);
    void Show();
    void CDSView_AddChild(CDSView* child, CDSView* anchor);
    void AddChild(CDSView* child) { CDSView_AddChild(child, NULL); }

    void EnterInputChain(const int* point);
    void LeaveInputChain(const int* point);
    CDSView* ResolveInputChainFromHitTest(const int* point);
    void SetInputChainHead();
    void CDSView_OnMouseUpModalInputRefresh();
    void CDSView_RefreshModalFocusFromChildren();
    void CDSView_TeardownModalFocusChain();
    bool CDSView_DisableWidget();
    ushort CDSView_DoModal(void* owner);
};
STATIC_ASSERT(sizeof(CDSView) == 0x68);
