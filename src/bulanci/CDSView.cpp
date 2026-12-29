#include "CDSView.h"
#include "_Globals.h"
#include "CDSApp.h"
#include "CDSQueue.h"
#include "CDSClassRegistry.h"

// !FUNC 0x0047c7d0 BEGIN
CDSClassRegistry eventHandlerInterface(4);
// !FUNC 0x0047c7d0 END

// !FUNC 0x0047e670 BEGIN
// VC8 generates the exit callback for eventHandlerInterface.
// !FUNC 0x0047e670 END

// !FUNC 0x0047c830 BEGIN
CDSClassRegistry userDataInterface(17);
// !FUNC 0x0047c830 END

// !FUNC 0x0047e6a0 BEGIN
// VC8 generates the exit callback for userDataInterface.
// !FUNC 0x0047e6a0 END

// !FUNC 0x00402880 BEGIN
/* 402880-402886 00006 */
CDSClassRegistry* IDSEventHandler::GetInterfaceTypeInfo() {
    return &eventHandlerInterface;
}
// !FUNC 0x00402880 END

// !FUNC 0x00402890 BEGIN
/* 402890-402896 00006 */
CDSClassRegistry* IDSUserData::GetInterfaceTypeInfo() {
    return &userDataInterface;
}
// !FUNC 0x00402890 END

// !FUNC 0x004032d0 BEGIN
/* 4032D0-40338A 000BA */
CDSView::CDSView() : bounds(0, 0, 0, 0), screenBounds(0, 0, 0, 0) {
    ResetViewState();
}
// !FUNC 0x004032d0 END

// !FUNC 0x0040b560 BEGIN
/* 40B560-40B637 000D7 */
CDSView::CDSView(const RECT& area) : bounds(area) {
    ResetViewState();
}
// !FUNC 0x0040b560 END

// !FUNC 0x0042beb0 BEGIN
/* 42BEB0-42BECE 0001E */
void CDSView::ResetViewState() {
    viewFlags = Visible;
    options = 0;
    anchors = 0;
    modalResult = 0;
    field40 = 0;
    focusedChild = 0;
    parent = 0;
}
// !FUNC 0x0042beb0 END

// !FUNC 0x00403390 BEGIN
/* 403390-403396 00006 */
ClassRegEntry* CDSView::GetObjectClassTable() {
    return &DAT_004b3bac;
}
// !FUNC 0x00403390 END

// !FUNC 0x004034a0 BEGIN
/* 4034A0-4034A8 00008 */
// Compiler-generated ReleaseObject adjustment for IDSEventHandler.
// !FUNC 0x004034a0 END

// !FUNC 0x0040ad90 BEGIN
/* 40AD90-40AD98 00008 */
// VC8 adjusts the IDSEventHandler pointer before deleting the view.
// !FUNC 0x0040ad90 END

// !FUNC 0x0040ada0 BEGIN
/* 40ADA0-40ADBE 0001E */
// VC8 emits the scalar deleting destructor from ~CDSView.
// !FUNC 0x0040ada0 END

// !FUNC 0x00416f40 BEGIN
/* 416F40-416F48 00008 */
// VC8 adjusts the IDSStreamable pointer before deleting the view.
// !FUNC 0x00416f40 END

// !FUNC 0x00423db0 BEGIN
/* 423DB0-423DB8 00008 */
// Compiler-generated ReleaseObject adjustment for IDSUserData.
// !FUNC 0x00423db0 END

// !FUNC 0x0042c040 BEGIN
/* 42C040-42C0B5 00075 */
void CDSView::CDSView_DispatchEvent(CDSEventRecord* event) {
    switch (event->category) {
    case 0x100:
        CDSApp_RouteSyntheticCloseEvent(event->message, event->first, event->second);
        break;
    case 0x200:
        OnEvent(event->message, event->first, event->second);
        break;
    case 0x400:
        CDSApp_BroadcastSyntheticEventToChildren(event->message, event->first, event->second);
        break;
    }
}
// !FUNC 0x0042c040 END

// !FUNC 0x0042c0c0 BEGIN
/* 42C0C0-42C0DB 0001B */
bool CDSView::CDSView_OnKeyDown(uchar key, bool systemKey) {
    if (focusedChild && (focusedChild->eventMask & 1))
        return focusedChild->CDSView_OnKeyDown(key, systemKey);
    return false;
}
// !FUNC 0x0042c0c0 END

// !FUNC 0x0042c0e0 BEGIN
/* 42C0E0-42C0FB 0001B */
bool CDSView::CDSView_OnKeyUp(uchar key, bool systemKey) {
    if (focusedChild && (focusedChild->eventMask & 2))
        return focusedChild->CDSView_OnKeyUp(key, systemKey);
    return false;
}
// !FUNC 0x0042c0e0 END

// !FUNC 0x0042c100 BEGIN
/* 42C100-42C11B 0001B */
bool CDSView::CDSView_OnChar(uchar character) {
    if (focusedChild && (focusedChild->eventMask & 4))
        return focusedChild->CDSView_OnChar(character);
    return false;
}
// !FUNC 0x0042c100 END

// !FUNC 0x0042ca30 BEGIN
/* 42CA30-42CADB 000AB */
void CDSView::Invalidate(const RECT* rect, bool erase) {
    if (!(viewFlags & Attached) || (!erase && !(viewFlags & Active)))
        return;
    if (!rect) {
        parent->Invalidate(&bounds, erase);
        return;
    }
    const CDSRect& frame = bounds;
    CDSRect area(rect->left, rect->top, rect->right, rect->bottom);
    area.left += frame.left;
    area.top += frame.top;
    area.right += frame.left;
    area.bottom += frame.top;
    area.Intersect(frame);
    if (!area.IsEmpty())
        parent->Invalidate(&area, erase);
}
// !FUNC 0x0042ca30 END

// !FUNC 0x0042cea0 BEGIN
/* 42CEA0-42CF43 000A3 */
CDSView::~CDSView() {
    if (DAT_004b3b90 == this)
        DAT_004b3b90 = 0;
    ClearAllChildren();
}
// !FUNC 0x0042cea0 END

// !FUNC 0x0042cf50 BEGIN
/* 42CF50-42CF58 00008 */
void CDSView::OnMouseDown(const int*, ushort) {
    AcquireKeyboardFocus();
}
// !FUNC 0x0042cf50 END

// !FUNC 0x0042bed0 BEGIN
/* 42BED0-42BF39 00069 */
void CDSView::SetAttached(bool attached) {
    if (attached) {
        if (!(viewFlags & Attached))
            OnShow(1);
        viewFlags |= Attached;
    } else {
        if (viewFlags & Attached)
            OnShow(0);
        viewFlags &= ~Attached;
    }
    for (CDSView* child = static_cast<CDSView*>(children.GetFirst()); child; child = child->nextSibling())
        child->SetAttached(attached);
}
// !FUNC 0x0042bed0 END

// !FUNC 0x0042bf40 BEGIN
/* 42BF40-42BFB9 00079 */
void CDSView::UpdateScreenCoordinates(bool recursive) {
    if (!DAT_004b3b88)
        return;
    screenBounds = bounds;
    if (parent) {
        screenBounds.left += parent->screenBounds.left;
        screenBounds.top += parent->screenBounds.top;
        screenBounds.right += parent->screenBounds.left;
        screenBounds.bottom += parent->screenBounds.top;
    }
    if (recursive) {
        for (CDSView* child = static_cast<CDSView*>(children.GetFirst()); child; child = child->nextSibling())
            child->UpdateScreenCoordinates(true);
    }
}
// !FUNC 0x0042bf40 END

// !FUNC 0x0042bfc0 BEGIN
/* 42BFC0-42BFF6 00036 */
void CDSView::AddChildInternal(CDSView* child, CDSView* anchor) {
    child->parent = this;
    children.InsertBefore(child, anchor);
    if (viewFlags & Attached) {
        child->SetAttached(true);
        child->UpdateScreenCoordinates(true);
    }
}
// !FUNC 0x0042bfc0 END

// !FUNC 0x0042c000 BEGIN
/* 42C000-42C03A 0003A */
void CDSView::DetachChildInternal(CDSView* child) {
    if (child->viewFlags & Attached)
        child->SetAttached(false);
    children.RemoveListNode(child, false);
    if (child == focusedChild)
        focusedChild = 0;
    child->parent = 0;
}
// !FUNC 0x0042c000 END

// !FUNC 0x0042d160 BEGIN
/* 42D160-42D19E 0003E */
void CDSView::DetachChild(CDSView* child) {
    if (child->viewFlags & Focused)
        child->ReleaseKeyboardFocus();
    bool visible = child->IsVisible();
    if (visible)
        child->Hide();
    DetachChildInternal(child);
    if (visible)
        child->Show();
}
// !FUNC 0x0042d160 END

// !FUNC 0x0042c660 BEGIN
/* 42C660-42C6C0 00060 */
CDSView* CDSView::FindNextFocusable(bool forward) {
    CDSView* current = focusedChild;
    if (!current) {
        current = static_cast<CDSView*>(forward ? children.GetLast() : children.GetFirst());
        if (!current)
            return 0;
    }
    CDSView* start = current;
    do {
        current = static_cast<CDSView*>(forward ? current->next : current->previous);
        if ((current->options & Focusable) && (current->viewFlags & (Visible | Disabled)) == Visible)
            break;
    } while (start != current);
    return current == start ? 0 : current;
}
// !FUNC 0x0042c660 END

// !FUNC 0x0042c6c0 BEGIN
/* 42C6C0-42C6F7 00037 */
void CDSView::ClearAllChildren() {
    while (CDSView* child = static_cast<CDSView*>(children.GetFirst())) {
        DetachChildInternal(child);
        child->ReleaseObject();
    }
}
// !FUNC 0x0042c6c0 END

// !FUNC 0x0042c160 BEGIN
/* 42C160-42C185 00025 */
void CDSView::MoveAfter(CDSView* anchor) {
    parent->children.MoveAfter(this, anchor);
    Invalidate(0, false);
}
// !FUNC 0x0042c160 END

// !FUNC 0x0042c190 BEGIN
/* 42C190-42C1B5 00025 */
void CDSView::MoveBefore(CDSView* anchor) {
    parent->children.MoveBefore(this, anchor);
    Invalidate(0, false);
}
// !FUNC 0x0042c190 END

// !FUNC 0x0042c230 BEGIN
/* 42C230-42C288 00058 */
bool CDSView::ReleaseKeyboardFocus() {
    if (viewFlags & Focused) {
        if ((options & 0x40) && !CanLoseFocus(4))
            return false;
        viewFlags &= ~Focused;
        if (parent) {
            parent->focusedChild = 0;
            parent->SendEvent(0x400, 3, reinterpret_cast<uint>(this), 0);
            Invalidate(0, false);
        }
    }
    return true;
}
// !FUNC 0x0042c230 END

// !FUNC 0x0042c290 BEGIN
/* 42C290-42C2DF 0004F */
void CDSView::SetActive(bool active) {
    if (active)
        viewFlags |= Active;
    else
        viewFlags &= ~Active;

    CDSView* child = static_cast<CDSView*>(children.GetFirst());
    while (child) {
        if (child->viewFlags & Visible)
            child->SetActive(active);
        child = child->nextSibling();
    }
}
// !FUNC 0x0042c290 END

// !FUNC 0x0042c3c0 BEGIN
/* 42C3C0-42C3D2 00012 */
void CDSView::EndModal(ushort result) {
    if (viewFlags & Modal)
        modalResult = result;
}
// !FUNC 0x0042c3c0 END

// !FUNC 0x0042c860 BEGIN
/* 42C860-42C879 00019 */
void CDSView::ClaimModalFocusOnPress() {
    if ((viewFlags & (Active | Disabled)) == Active) {
        SetInputChainHead();
        DAT_004b3b94 = this;
    }
}
// !FUNC 0x0042c860 END

// !FUNC 0x0042c880 BEGIN
/* 42C880-42C8DB 0005B */
void CDSView::UpdateInputChainOnMouseMove() {
    CDSApp* app = static_cast<CDSApp*>(DAT_004b3b88);
    if (!app)
        return;
    const int* point = app->mousePosition;
    if (HitTest(point) || DAT_004b3b94) {
        ResolveInputChainFromHitTest(point)->SetInputChainHead();
    } else if (DAT_004b3b90) {
        for (CDSView* old = DAT_004b3b90; old; old = old->parent)
            old->LeaveInputChain(point);
        DAT_004b3b90 = 0;
    }
}
// !FUNC 0x0042c880 END

// !FUNC 0x0042c8e0 BEGIN
/* 42C8E0-42C957 00077 */
bool CDSView::AcquireKeyboardFocus() {
    if (!(viewFlags & Focused) && parent) {
        if (parent->AcquireKeyboardFocus() && (options & 1) &&
            (viewFlags & (Visible | Disabled)) == Visible &&
            (!parent->focusedChild || parent->focusedChild->ReleaseKeyboardFocus())) {
            viewFlags |= Focused;
            parent->focusedChild = this;
            parent->SendEvent(0x400, 2, reinterpret_cast<uint>(this), 0);
            Invalidate(0, false);
            return true;
        }
        return false;
    }
    // Q14: The fallback returns only the keyboard-focus option.
    return options & 1 ? true : false;
}
// !FUNC 0x0042c8e0 END

// !FUNC 0x0042c960 BEGIN
/* 42C960-42C990 00030 */
void CDSView::UpdateFocusOnShow() {
    CDSApp* app = static_cast<CDSApp*>(DAT_004b3b88);
    if (app && !DAT_004b3b94 && HitTest(app->mousePosition))
        UpdateInputChainOnMouseMove();
}
// !FUNC 0x0042c960 END

// !FUNC 0x0042c990 BEGIN
/* 42C990-42C9E2 00052 */
void CDSView::Show() {
    if (!(viewFlags & Visible)) {
        viewFlags |= Visible;
        if (DAT_004b3b88 && ((parent && (parent->viewFlags & Active)) || DAT_004b3b88 == this)) {
            SetActive(true);
            if (!(viewFlags & Disabled))
                UpdateFocusOnShow();
            Invalidate(0, false);
        }
    }
}
// !FUNC 0x0042c990 END

// !FUNC 0x0042c9f0 BEGIN
/* 42C9F0-42CA22 00032 */
bool CDSView::CDSView_EnableWidget() {
    if (viewFlags & Disabled) {
        viewFlags &= ~Disabled;
        if (viewFlags & Active) {
            UpdateFocusOnShow();
            Invalidate(0, false);
        }
        return true;
    }
    return false;
}
// !FUNC 0x0042c9f0 END


// !FUNC 0x0042d0b0 BEGIN
/* 42D0B0-42D156 000A6 */
void CDSView::CDSView_AddChild(CDSView* child, CDSView* anchor) {
    if (child->options & (CenterHorizontally | CenterVertically)) {
        CDSRect rect = child->bounds;
        int x = rect.left;
        int y = rect.top;
        int width = rect.right - x;
        int height = rect.bottom - y;
        if (child->options & CenterHorizontally)
            x = (bounds.right - bounds.left - width) / 2;
        if (child->options & CenterVertically)
            y = (bounds.bottom - bounds.top - height) / 2;
        child->SetPosition(x, y);
    }
    bool visible = child->IsVisible();
    if (visible)
        child->Hide();
    AddChildInternal(child, anchor);
    if (visible)
        child->Show();
    if (!focusedChild)
        child->AcquireKeyboardFocus();
}
// !FUNC 0x0042d0b0 END

// !FUNC 0x0042c120 BEGIN
/* 42C120-42C138 00018 */
void CDSView::EnterInputChain(const int* point) {
    viewFlags |= MouseOver;
    if (eventMask & 8)
        OnMouseEnter(point);
}
// !FUNC 0x0042c120 END

// !FUNC 0x0042c140 BEGIN
/* 42C140-42C156 00016 */
void CDSView::LeaveInputChain(const int* point) {
    viewFlags &= ~MouseOver;
    if (eventMask & 8)
        OnMouseLeave(point);
}
// !FUNC 0x0042c140 END

// !FUNC 0x0042c1c0 BEGIN
/* 42C1C0-42C22A 0006A */
CDSView* CDSView::ResolveInputChainFromHitTest(const int* point) {
    if (DAT_004b3b94)
        return DAT_004b3b94;
    for (CDSView* child = static_cast<CDSView*>(children.GetLast()); child; child = child->previousSibling()) {
        if ((child->viewFlags & (Active | Disabled)) == Active && child->HitTest(point))
            return child->ResolveInputChainFromHitTest(point);
    }
    return this;
}
// !FUNC 0x0042c1c0 END

// !FUNC 0x0042c7f0 BEGIN
/* 42C7F0-42C854 00064 */
void CDSView::SetInputChainHead() {
    if (!DAT_004b3b88)
        return;
    if (DAT_004b3b90 != this) {
        CDSView* old = DAT_004b3b90;
        const int* point = static_cast<CDSApp*>(DAT_004b3b88)->mousePosition;
        CDSView* common = this;
        while (common && !(common->viewFlags & MouseOver)) {
            common->EnterInputChain(point);
            common = common->parent;
        }
        if (old) {
            while (common != old) {
                old->LeaveInputChain(point);
                old = old->parent;
            }
        }
        DAT_004b3b90 = this;
    }
    RefreshInputChainCursor();
}
// !FUNC 0x0042c7f0 END

// !FUNC 0x0042c430 BEGIN
/* 42C430-42C474 00044 */
void CDSView::CDSView_GetParentBounds(CDSRect::Size& minimum, CDSRect::Size& maximum) {
    minimum.width = 0;
    minimum.height = 0;
    CDSView* container = parent;
    if (container) {
        int height = container->bounds.bottom - container->bounds.top;
        int width = container->bounds.right - container->bounds.left;
        maximum.width = width;
        maximum.height = height;
    } else {
        maximum.width = 0x7fff;
        maximum.height = 0x7fff;
    }
}
// !FUNC 0x0042c430 END

// !FUNC 0x0042c480 BEGIN
/* 42C480-42C53F 000BF */
void CDSView::CDSView_SetRect(CDSRect* rect) {
    CDSRect::Size delta = {
        (rect->right - rect->left) - (bounds.right - bounds.left),
        (rect->bottom - rect->top) - (bounds.bottom - bounds.top)
    };
    bounds = *rect;
    if (viewFlags & Attached)
        UpdateScreenCoordinates(!(delta.width | delta.height));
    CDSView* child = GetFirstChild();
    if (child && (delta.width | delta.height)) {
        CDSRect area;
        do {
            child->ComputeAnchoredRect(&area, delta);
            child->AdaptDisplayRect(&area);
            child = child->nextSibling();
        } while (child);
    }
}
// !FUNC 0x0042c480 END

// !FUNC 0x0042c540 BEGIN
/* 42C540-42C57B 0003B */
void CDSView::AdjustAnchoredEdge(long& edge, int extent, int delta) {
    if (anchors & 0x10) {
        int previous = extent - delta;
        edge = (edge * extent + previous / 2) / previous;
    } else {
        edge += delta;
    }
}
// !FUNC 0x0042c540 END

// !FUNC 0x0042c580 BEGIN
/* 42C580-42C658 000D8 */
void CDSView::ComputeAnchoredRect(CDSRect* area, const CDSRect::Size& delta) {
    const CDSRect& container = parent->bounds;
    int height = container.bottom - container.top;
    int width = container.right - container.left;
    *area = bounds;
    if (anchors & 1)
        AdjustAnchoredEdge(area->left, width, delta.width);
    if (anchors & 4)
        AdjustAnchoredEdge(area->right, width, delta.width);
    if (anchors & 2)
        AdjustAnchoredEdge(area->top, height, delta.height);
    if (anchors & 8)
        AdjustAnchoredEdge(area->bottom, height, delta.height);
    CDSRect::Size minimum = {}, maximum = {};
    CDSView_GetParentBounds(minimum, maximum);
    area->ClampSize(minimum, maximum);
}
// !FUNC 0x0042c580 END

// !FUNC 0x0042c770 BEGIN
/* 42C770-42C7CD 0005D */
void CDSView::CDSApp_BroadcastSyntheticEventToChildren(ushort message, uint first, uint second) {
    CDSEventRecord event;
    event.category = 0x200;
    event.message = message;
    event.first = first;
    event.second = second;
    for (CDSView* child = static_cast<CDSView*>(children.GetFirst()); child; child = child->nextSibling())
        child->DispatchEvent(&event);
}
// !FUNC 0x0042c770 END

// !FUNC 0x0042c7d0 BEGIN
/* 42C7D0-42C7E4 00014 */
void CDSView::CDSApp_RouteSyntheticCloseEvent(ushort message, uint, uint) {
    if (message & 0x8000)
        EndModal(message);
}
// !FUNC 0x0042c7d0 END

// !FUNC 0x0042cae0 BEGIN
/* 42CAE0-42CBA8 000C8 */
bool CDSView::AdaptDisplayRect(CDSRect* rect) {
    struct {
        CDSRect::Size minimum, maximum;
    } limits;
    limits.minimum.width = 0;
    limits.minimum.height = 0;
    limits.maximum.width = 0;
    limits.maximum.height = 0;
    CDSView_GetParentBounds(limits.minimum, limits.maximum);
    rect->ClampSize(limits.minimum, limits.maximum);
    if (!(*rect == bounds)) {
        bool active = (viewFlags & Active) != 0;
        if (active) {
            Invalidate(0, false);
            SetActive(false);
        }
        CDSView_SetRect(rect);
        if (active) {
            SetActive(true);
            Invalidate(0, false);
            if (DAT_004b3b8c)
                DAT_004b3b8c->UpdateInputChainOnMouseMove();
        }
        return true;
    }
    return false;
}
// !FUNC 0x0042cae0 END

// !FUNC 0x0042ccf0 BEGIN
/* 42CCF0-42CE30 00140 */
void CDSView::Render() {
    CDSView* child = GetFirstChild();
    if (child) {
        IDSImage* image = static_cast<CDSApp*>(DAT_004b3b88)->GetBackBuffer();
        CDSRect& clip = image->clip;
        CDSRect savedClip(0, 0, 0, 0);
        savedClip = clip;
        CDSRect savedArea = DAT_004b3b9c;
        do {
            if (child->viewFlags & Active) {
                DAT_004b3b9c.Intersect(child->screenBounds);
                if (!DAT_004b3b9c.IsEmpty()) {
                    image->ResetClip();
                    clip.Intersect(DAT_004b3b9c);
                    child->Render();
                }
                DAT_004b3b9c = savedArea;
            }
            child = child->nextSibling();
        } while (child);
        image->ResetClip();
        clip.Intersect(savedClip);
    }
}
// !FUNC 0x0042ccf0 END

// !FUNC 0x0042cf60 BEGIN
/* 42CF60-42CF99 00039 */
void CDSView::CDSView_OnMouseUpModalInputRefresh() {
    CDSApp* app = static_cast<CDSApp*>(DAT_004b3b88);
    if (app) {
        DAT_004b3b94 = 0;
        if (DAT_004b3b8c && !HitTest(app->mousePosition))
            DAT_004b3b8c->UpdateInputChainOnMouseMove();
    }
}
// !FUNC 0x0042cf60 END

// !FUNC 0x0042cfa0 BEGIN
/* 42CFA0-42CFE9 00049 */
void CDSView::CDSView_RefreshModalFocusFromChildren() {
    if (DAT_004b3b94 == this) {
        CDSView_OnMouseUpModalInputRefresh();
        return;
    }
    for (CDSView* child = static_cast<CDSView*>(children.GetFirst()); child; child = child->nextSibling()) {
        if (child->viewFlags & MouseOver) {
            child->CDSView_RefreshModalFocusFromChildren();
            return;
        }
    }
}
// !FUNC 0x0042cfa0 END

// !FUNC 0x0042cff0 BEGIN
/* 42CFF0-42D03F 0004F */
void CDSView::CDSView_TeardownModalFocusChain() {
    if (DAT_004b3b88 && (viewFlags & MouseOver)) {
        if (DAT_004b3b94)
            CDSView_RefreshModalFocusFromChildren();
        if (DAT_004b3b8c) {
            const int* point = static_cast<CDSApp*>(DAT_004b3b88)->mousePosition;
            if (HitTest(point))
                DAT_004b3b8c->UpdateInputChainOnMouseMove();
        }
    }
}
// !FUNC 0x0042cff0 END

// !FUNC 0x0042cbb0 BEGIN
/* 42CBB0-42CBE7 00037 */
void CDSView::GrowBy(int dx, int dy) {
    CDSRect rect = bounds;
    rect.right += dx;
    rect.bottom += dy;
    AdaptDisplayRect(&rect);
}
// !FUNC 0x0042cbb0 END

// !FUNC 0x0042cbf0 BEGIN
/* 42CBF0-42CC29 00039 */
void CDSView::SetSize(int width, int height) {
    CDSRect rect(bounds.left, bounds.top, bounds.left + width, bounds.top + height);
    AdaptDisplayRect(&rect);
}
// !FUNC 0x0042cbf0 END

// !FUNC 0x0042cc30 BEGIN
/* 42CC30-42CC77 00047 */
void CDSView::OffsetRectAndAdapt(int dx, int dy) {
    CDSRect rect = bounds;
    rect.left += dx;
    rect.top += dy;
    rect.right += dx;
    rect.bottom += dy;
    AdaptDisplayRect(&rect);
}
// !FUNC 0x0042cc30 END

// !FUNC 0x0042cc80 BEGIN
/* 42CC80-42CCCB 0004B */
void CDSView::SetPosition(int x, int y) {
    CDSRect rect(x, y, x + (bounds.right - bounds.left), y + (bounds.bottom - bounds.top));
    AdaptDisplayRect(&rect);
}
// !FUNC 0x0042cc80 END

// !FUNC 0x0042d040 BEGIN
/* 42D040-42D075 00035 */
void CDSView::Hide() {
    if (viewFlags & Visible) {
        viewFlags &= ~Visible;
        if (viewFlags & Active) {
            SetActive(false);
            CDSView_TeardownModalFocusChain();
            Invalidate(0, true);
        }
    }
}
// !FUNC 0x0042d040 END

// !FUNC 0x0042d080 BEGIN
/* 42D080-42D0B0 00030 */
bool CDSView::CDSView_DisableWidget() {
    if (!(viewFlags & Disabled)) {
        viewFlags |= Disabled;
        if (viewFlags & Active) {
            CDSView_TeardownModalFocusChain();
            Invalidate(0, false);
        }
        return true;
    }
    return false;
}
// !FUNC 0x0042d080 END

// !FUNC 0x0042d1a0 BEGIN
/* 42D1A0-42D2CA 0012A */
ushort CDSView::CDSView_DoModal(void* owner) {
    if (!DAT_004b3b88)
        return 0x8003;

    CDSView* host = static_cast<CDSView*>(owner);
    bool added = false;
    if (host && !parent) {
        if (!(host->viewFlags & Active))
            return 0x8003;
        host->CDSView_AddChild(this, 0);
        added = true;
    } else if (parent && !(parent->viewFlags & Active)) {
        return 0x8003;
    }

    CDSView* previous = DAT_004b3b8c;
    CDSView* focus = parent ? parent->focusedChild : 0;
    bool visible = IsVisible();
    DAT_004b3b8c = this;
    AcquireKeyboardFocus();
    viewFlags |= Modal;
    if (!visible)
        Show();
    Invalidate(0, false);
    do {
        modalResult = 0;
        while (!modalResult)
            static_cast<CDSApp*>(DAT_004b3b88)->PumpTick();
    } while ((options & 0x40) && !CanLoseFocus(modalResult));
    Invalidate(0, false);
    if (!visible)
        Hide();
    viewFlags &= ~Modal;
    DAT_004b3b8c = previous;
    if (focus)
        focus->AcquireKeyboardFocus();
    if (added)
        host->DetachChild(this);
    return modalResult;
}
// !FUNC 0x0042d1a0 END

// !FUNC 0x0042ec40 BEGIN
/* 42EC40-42EC8C 0004C */
bool IDSEventHandler::SendEvent(ushort category, ushort message, uint first, uint second) {
    if (!(eventMask & category))
        return false;
    CDSEventRecord event;
    event.category = category;
    event.message = message;
    event.first = first;
    event.second = second;
    event.target = this;
    CDSView_DispatchEvent(&event);
    return true;
}
// !FUNC 0x0042ec40 END

// !FUNC 0x0042ec90 BEGIN
/* 42EC90-42ECB2 00022 */
bool IDSEventHandler::DispatchEvent(CDSEventRecord* event) {
    if (!(eventMask & event->category))
        return false;
    event->target = this;
    CDSView_DispatchEvent(event);
    return true;
}
// !FUNC 0x0042ec90 END

// !FUNC 0x0042ecc0 BEGIN
/* 42ECC0-42ECE5 00025 */
bool IDSEventHandler::SendEventIfPresent(IDSEventHandler* target, ushort category, ushort message, uint first, uint second) {
    return target ? target->SendEvent(category, message, first, second) : false;
}
// !FUNC 0x0042ecc0 END

// !FUNC 0x0042f590 BEGIN
/* 42F590-42F5B5 00025 */
bool IDSEventHandler::PostEventIfPresent(IDSEventHandler* target, ushort category, ushort message, uint first, uint second) {
    return target ? target->PostEvent(category, message, first, second) : false;
}
// !FUNC 0x0042f590 END

// !FUNC 0x0042f390 BEGIN
/* 42F390-42F3DD 0004D */
bool IDSEventHandler::PostEvent(ushort category, ushort message, uint first, uint second) {
    if (!(eventMask & category))
        return false;
    CDSEventRecord event;
    event.category = category;
    event.message = message;
    event.first = first;
    // Q14: Set the queue destination before the final payload word.
    event.target = this;
    event.second = second;
    return DAT_004b7bf0->CDSQueue_Push(&event);
}
// !FUNC 0x0042f390 END

// !FUNC 0x0042f3e0 BEGIN
/* 42F3E0-42F404 00024 */
bool IDSEventHandler::PostEvent(CDSEventRecord* event) {
    if (!(eventMask & event->category))
        return false;
    event->target = this;
    return DAT_004b7bf0->CDSQueue_Push(event);
}
// !FUNC 0x0042f3e0 END

// !FUNC 0x004028a0 BEGIN
/* 4028A0-4028CA 0002A */
bool CDSView::HitTest(const int* point) {
    // Q14: Read the two coordinates before testing the four edges.
    int y = point[1];
    int x = point[0];
    return screenBounds.left <= x && screenBounds.top <= y &&
           screenBounds.right > x && screenBounds.bottom > y;
}
// !FUNC 0x004028a0 END

// !FUNC 0x0042c2e0 BEGIN
/* 42C2E0-42C318 00038 */
uint CDSView::GetViewDataSize() {
    uint bytes = 0;
    for (CDSView* child = static_cast<CDSView*>(children.GetFirst()); child; child = child->nextSibling())
        bytes += child->GetViewDataSize();
    return bytes;
}
// !FUNC 0x0042c2e0 END

// !FUNC 0x0042c320 BEGIN
/* 42C320-42C364 00044 */
void CDSView::SaveViewData(void* data) {
    uchar* cursor = static_cast<uchar*>(data);
    for (CDSView* child = static_cast<CDSView*>(children.GetFirst()); child; child = child->nextSibling()) {
        child->SaveViewData(cursor);
        cursor += child->GetViewDataSize();
    }
}
// !FUNC 0x0042c320 END

// !FUNC 0x0042c370 BEGIN
/* 42C370-42C3B4 00044 */
void CDSView::LoadViewData(const void* data) {
    const uchar* cursor = static_cast<const uchar*>(data);
    for (CDSView* child = static_cast<CDSView*>(children.GetFirst()); child; child = child->nextSibling()) {
        child->LoadViewData(cursor);
        cursor += child->GetViewDataSize();
    }
}
// !FUNC 0x0042c370 END

// !FUNC 0x0042c3e0 BEGIN
/* 42C3E0-42C426 00046 */
bool CDSView::CanLoseFocus(int reason) {
    for (CDSView* child = static_cast<CDSView*>(children.GetFirst()); child; child = child->nextSibling()) {
        if (!child->CanLoseFocus(reason))
            return false;
    }
    return true;
}
// !FUNC 0x0042c3e0 END

// !FUNC 0x00438f80 BEGIN
/* 438F80-438F83 00003 */
void CDSView::OnEvent(ushort, uint, uint) {
}
// !FUNC 0x00438f80 END

// !FUNC 0x0042c700 BEGIN
/* 42C700-42C768 00068 */
void CDSView::RefreshInputChainCursor() {
    if (!DAT_004b3b88)
        return;
    CDSView* view = DAT_004b3b90;
    if (!view)
        view = DAT_004b3b88->ResolveInputChainFromHitTest(static_cast<CDSApp*>(DAT_004b3b88)->mousePosition);
    for (; view; view = view->parent) {
        if (view->options & 0x10) {
            uint index = view->GetCursor(static_cast<CDSApp*>(DAT_004b3b88)->mousePosition);
            if (index) {
                static_cast<CDSApp*>(DAT_004b3b88)->SetMouseIndex(index);
                return;
            }
        }
    }
    static_cast<CDSApp*>(DAT_004b3b88)->SetMouseIndex(0);
}
// !FUNC 0x0042c700 END

// !FUNC 0x0042ce30 BEGIN
/* 42CE30-42CE94 00064 */
void* __cdecl CDSView::CreateObject() {
    return new CDSView;
}
// !FUNC 0x0042ce30 END

