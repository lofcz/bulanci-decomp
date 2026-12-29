#pragma once

#include <globals.h>
#include "CDSChain.h"
#include "CDSImage.h"
#include "CDSRect.h"
#include "IDSInterface.h"

class CDSQueue;
class IDSEventHandler;
struct CDSEventRecord {
    enum Category : ushort {
        Nothing = 0, KeyDown = 1, KeyUp = 2, Character = 4,
        MouseMove = 8, MouseDown = 0x10, MouseUp = 0x20, DoubleClick = 0x40,
        Command = 0x100, Notify = 0x200, Broadcast = 0x400,
        KeyboardEvents = KeyDown | KeyUp | Character,
        MouseEvents = MouseMove | MouseDown | MouseUp | DoubleClick,
        AllEvents = KeyboardEvents | MouseEvents | Command | Notify | Broadcast
    };
    enum CommandId {
        NoCommand = 0, CloseMask = 0x8000, Accept = 0x8002, Cancel = 0x8003, Quit = 0x8004
    };
    enum Notification {
        FocusGained = 2, FocusLost = 3, ValidateFocus = 4,
        DefaultAction = 6, ScrollChanged = 7, AppActivated = 8, AppDeactivated = 9
    };

    IDSEventHandler* target;
    Category category;
    union {
        struct {
            ushort message;
            uint first;
            uint second;
        };
        struct {
            uchar key;
            bool systemKey;
        };
        struct {
            ushort buttons;
            IDSImage::Point mouse;
        };
    };

    static uint SenderData(const void* sender) { return reinterpret_cast<uint>(sender); }

    template<class T>
    static T* Sender(uint data) { return reinterpret_cast<T*>(data); }
};
STATIC_ASSERT(sizeof(CDSEventRecord) == 0x14);

class __declspec(novtable) IDSEventHandler : public IDSInterface {
    static CDSQueue* eventQueue;
    static int handlerCount;
public:
    enum { InterfaceId = 4 };
    static CDSClassRegistry interfaceInfo;

    virtual CDSClassRegistry* GetInterfaceTypeInfo();
    IDSEventHandler();
    virtual ~IDSEventHandler();
    static bool HasPendingEvent();
    static void DispatchOneEvent();
protected:
    ushort eventMask;
public:
    int AcceptsEvent(CDSEventRecord::Category category) const { return eventMask & category; }
    void EnableEvents(ushort mask) { eventMask |= mask; }
    void ConsumeEvent(CDSEventRecord* event) {
        event->category = CDSEventRecord::Nothing;
        event->second = CDSEventRecord::SenderData(this);
    }
    virtual void HandleEvent(CDSEventRecord* event) = 0;
    bool SendEvent(CDSEventRecord::Category category, ushort message, uint first, uint second);
    bool DispatchEvent(CDSEventRecord* event);
    static bool SendEventIfPresent(IDSEventHandler* target, CDSEventRecord::Category category, ushort message, uint first, uint second);
    static bool PostEventIfPresent(IDSEventHandler* target, CDSEventRecord::Category category, ushort message, uint first, uint second);
    bool PostEvent(CDSEventRecord::Category category, ushort message, uint first, uint second);
    bool PostEvent(CDSEventRecord* event);
};

class __declspec(novtable) IDSUserData : public IDSInterface {
public:
    enum { InterfaceId = 17 };
    static CDSClassRegistry interfaceInfo;

    virtual CDSClassRegistry* GetInterfaceTypeInfo();
protected:
    IDSUserData() : userData(0) {}
    uint userData;
};

class CDSView : public CDSChained, public IDSEventHandler, public IDSUserData {
    static CDSInterfaceLink eventHandlerLink;
    static CDSInterfaceLink userDataLink;

    friend class CGaming;
    friend class IDSBitmap;
public:
    enum { ClassId = 0x17 };
    static ClassRegEntry classInfo;

    virtual ClassRegEntry* GetObjectClassTable();
    virtual ~CDSView();
    static CDSView* GetModalView() { return modalView; }
    static void RefreshInputChainCursor();
    static void* __cdecl CreateObject();
    virtual void ReleaseObject();
    virtual CDSObject* GetOwner();
    virtual uint GetViewDataSize();
    virtual void SaveViewData(void* data);
    virtual void LoadViewData(const void* data);
    virtual uint GetCursor(const IDSImage::Point* point);
    virtual bool HitTest(const IDSImage::Point* point);
    virtual bool AdaptDisplayRect(CDSRect* rect);
    virtual void Invalidate(const RECT* rect, bool erase);
    virtual void ComputeAnchoredRect(CDSRect* area, const CDSRect::Size& delta);
    virtual void SetBounds(CDSRect* rect);
    virtual void GetSizeLimits(CDSRect::Size& minimum, CDSRect::Size& maximum);
    virtual bool CanLoseFocus(int reason);
    virtual void Render();
    virtual void OnShow(bool shown);
    virtual void OnMouseMove(const IDSImage::Point* point);
    virtual void OnMouseEnter(const IDSImage::Point* point);
    virtual void OnMouseLeave(const IDSImage::Point* point);
    virtual void OnMouseDown(const IDSImage::Point* point, ushort buttons);
    virtual void OnMouseUp(const IDSImage::Point* point, ushort buttons);
    virtual void OnDoubleClick(const IDSImage::Point* point, ushort buttons);
    virtual bool OnKeyDown(uchar key, bool systemKey);
    virtual bool OnKeyUp(uchar key, bool systemKey);
    virtual bool OnChar(uchar character);
    virtual void OnBroadcast(ushort message, uint first, uint second);
    virtual void OnCommand(ushort message, uint first, uint second);
    virtual void OnEvent(ushort message, uint first, uint second);

    enum { NoCursor = 0 };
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
        return NULL;
    }
    CDSView* previousSibling() {
        if (parent) {
            CDSChain& siblings = parent->children;
            return static_cast<CDSView*>(siblings.GetPrevious(this));
        }
        return NULL;
    }
protected:
    static CDSView* modalView;
    static CDSView* mouseOverView;
    static CDSView* mouseCapture;
    static CDSRect renderClip;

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
        GetSizeLimits(limits.minimum, limits.maximum);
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
    void CaptureMouse();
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
    bool Enable();
    void ResetViewState();
    void SetAttached(bool attached);
    void SetPosition(int x, int y);
    void Hide();
    void UpdateScreenCoordinates(bool recursive);
    virtual void HandleEvent(CDSEventRecord* event);
    bool SendControlEvent(CDSEventRecord::Category category, ushort message) {
        return SendEventIfPresent(parent, category, message, CDSEventRecord::SenderData(this), 0);
    }
    static CDSView* EventSender(uint address) {
        return CDSEventRecord::Sender<CDSView>(address);
    }

    void AddChildInternal(CDSView* child, CDSView* anchor);
    void DetachChildInternal(CDSView* child);
    void DetachChild(CDSView* child);
    void EndModal(ushort result);
    void Show();
    void AddChild(CDSView* child, CDSView* anchor);
    void AddChild(CDSView* child) { AddChild(child, NULL); }

    void EnterInputChain(const IDSImage::Point* point);
    void LeaveInputChain(const IDSImage::Point* point);
    CDSView* ResolveInputChainFromHitTest(const IDSImage::Point* point);
    void SetInputChainHead();
    void ReleaseMouseCapture();
    void ReleaseChildCapture();
    void UpdateMouseAfterHide();
    bool Disable();
    ushort DoModal(CDSView* host);
};
STATIC_ASSERT(sizeof(CDSView) == 0x68);
