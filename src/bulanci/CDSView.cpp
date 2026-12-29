#include "CDSView.h"
#include "_Globals.h"
#include "CDSApp.h"
#include "CDSClassRegistry.h"
#include <limits.h>

CDSView* CDSView::mouseCapture;

// !FUNC 0x0047c690 BEGIN
ClassRegEntry DAT_004b3bac(23, &DAT_004b7bfc, CDSView::CreateObject);
// !FUNC 0x0047c690 END

// !FUNC 0x0047e5f0 BEGIN
// !FUNC 0x0047e5f0 END

// !FUNC 0x0047c6c0 BEGIN
CDSInterfaceLink viewEventHandler(&DAT_004b3bac, &eventHandlerInterface,
    CastClassInterface<CDSView, IDSEventHandler>);
// !FUNC 0x0047c6c0 END

// !FUNC 0x0047e600 BEGIN
// !FUNC 0x0047e600 END

// !FUNC 0x0047c6f0 BEGIN
CDSInterfaceLink viewUserData(&DAT_004b3bac, &userDataInterface,
    CastClassInterface<CDSView, IDSUserData>);
// !FUNC 0x0047c6f0 END

// !FUNC 0x0047e610 BEGIN
// !FUNC 0x0047e610 END

CDSObject* CDSView::GetOwner() { return this; }
void CDSView::ReleaseObject() { delete this; }
uint CDSView::GetCursor(const int*) { return 0; }
void CDSView::OnShow(uchar) {}
void CDSView::OnMouseMove(const int*) {}
void CDSView::OnMouseEnter(const int*) {}
void CDSView::OnMouseLeave(const int*) {}
void CDSView::OnMouseUp(const int*, ushort) {}
void CDSView::OnDoubleClick(const int*, ushort) {}

// !FUNC 0x004032d0 BEGIN
// !FUNC 0x004032d0 END

// !FUNC 0x0040b560 BEGIN
// !FUNC 0x0040b560 END

// !FUNC 0x0042beb0 BEGIN
void CDSView::ResetViewState() {
    viewFlags = Visible;
    options = 0;
    anchors = 0;
    modalResult = 0;
    reserved = 0;
    focusedChild = 0;
    parent = 0;
}
// !FUNC 0x0042beb0 END

// !FUNC 0x00403390 BEGIN
ClassRegEntry* CDSView::GetObjectClassTable() {
    return &DAT_004b3bac;
}
// !FUNC 0x00403390 END

// !FUNC 0x004034a0 BEGIN
// !FUNC 0x004034a0 END

// !FUNC 0x0040ad90 BEGIN
// !FUNC 0x0040ad90 END

// !FUNC 0x0040ada0 BEGIN
// !FUNC 0x0040ada0 END

// !FUNC 0x00416f40 BEGIN
// !FUNC 0x00416f40 END

// !FUNC 0x00423db0 BEGIN
// !FUNC 0x00423db0 END

// !FUNC 0x0042c040 BEGIN
void CDSView::CDSView_DispatchEvent(CDSEventRecord* event) {
    switch (event->category) {
    case CDSEventRecord::Command:
        CDSApp_RouteSyntheticCloseEvent(event->message, event->first, event->second);
        break;
    case CDSEventRecord::Notify:
        OnEvent(event->message, event->first, event->second);
        break;
    case CDSEventRecord::Broadcast:
        CDSApp_BroadcastSyntheticEventToChildren(event->message, event->first, event->second);
        break;
    }
}
// !FUNC 0x0042c040 END

// !FUNC 0x0042c0c0 BEGIN
bool CDSView::CDSView_OnKeyDown(uchar key, bool systemKey) {
    if (focusedChild && (focusedChild->eventMask & CDSEventRecord::KeyDown))
        return focusedChild->CDSView_OnKeyDown(key, systemKey);
    return false;
}
// !FUNC 0x0042c0c0 END

// !FUNC 0x0042c0e0 BEGIN
bool CDSView::CDSView_OnKeyUp(uchar key, bool systemKey) {
    if (focusedChild && (focusedChild->eventMask & CDSEventRecord::KeyUp))
        return focusedChild->CDSView_OnKeyUp(key, systemKey);
    return false;
}
// !FUNC 0x0042c0e0 END

// !FUNC 0x0042c100 BEGIN
bool CDSView::CDSView_OnChar(uchar character) {
    if (focusedChild && (focusedChild->eventMask & CDSEventRecord::Character))
        return focusedChild->CDSView_OnChar(character);
    return false;
}
// !FUNC 0x0042c100 END

// !FUNC 0x0042ca30 BEGIN
void CDSView::Invalidate(const RECT* rect, bool erase) {
    if (!(viewFlags & Attached) || (!erase && !(viewFlags & Active)))
        return;
    if (!rect) {
        parent->Invalidate(&bounds, erase);
        return;
    }
    const CDSRect& frame = bounds;
    CDSRect area(rect->left, rect->top, rect->right, rect->bottom);
    area.OffsetByOrigin(frame);
    area.Intersect(frame);
    if (!area.IsEmpty())
        parent->Invalidate(&area, erase);
}
// !FUNC 0x0042ca30 END

// !FUNC 0x0042cea0 BEGIN
CDSView::~CDSView() {
    if (DAT_004b3b90 == this)
        DAT_004b3b90 = 0;
    ClearAllChildren();
}
// !FUNC 0x0042cea0 END

// !FUNC 0x0042cf50 BEGIN
void CDSView::OnMouseDown(const int*, ushort) {
    AcquireKeyboardFocus();
}
// !FUNC 0x0042cf50 END

// !FUNC 0x0042bed0 BEGIN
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
    for (CDSView* child = GetFirstChild(); child; child = child->nextSibling())
        child->SetAttached(attached);
}
// !FUNC 0x0042bed0 END

// !FUNC 0x0042bf40 BEGIN
void CDSView::UpdateScreenCoordinates(bool recursive) {
    if (!DAT_004b3b88)
        return;
    screenBounds = bounds;
    if (parent)
        screenBounds.OffsetByOrigin(parent->screenBounds);
    if (recursive) {
        for (CDSView* child = GetFirstChild(); child; child = child->nextSibling())
            child->UpdateScreenCoordinates(true);
    }
}
// !FUNC 0x0042bf40 END

// !FUNC 0x0042bfc0 BEGIN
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
CDSView* CDSView::FindNextFocusable(bool forward) {
    CDSView* current = focusedChild;
    if (!current) {
        current = forward ? GetLastChild() : GetFirstChild();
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
void CDSView::ClearAllChildren() {
    while (CDSView* child = GetFirstChild()) {
        DetachChildInternal(child);
        child->ReleaseObject();
    }
}
// !FUNC 0x0042c6c0 END

// !FUNC 0x0042c160 BEGIN
void CDSView::MoveAfter(CDSView* anchor) {
    parent->children.MoveAfter(this, anchor);
    Invalidate(0, false);
}
// !FUNC 0x0042c160 END

// !FUNC 0x0042c190 BEGIN
void CDSView::MoveBefore(CDSView* anchor) {
    parent->children.MoveBefore(this, anchor);
    Invalidate(0, false);
}
// !FUNC 0x0042c190 END

// !FUNC 0x0042c230 BEGIN
bool CDSView::ReleaseKeyboardFocus() {
    if (viewFlags & Focused) {
        if ((options & ValidateOnExit) && !CanLoseFocus(CDSEventRecord::ValidateFocus))
            return false;
        viewFlags &= ~Focused;
        if (parent) {
            parent->focusedChild = 0;
            parent->SendEvent(CDSEventRecord::Broadcast, CDSEventRecord::FocusLost, reinterpret_cast<uint>(this), 0);
            Invalidate(0, false);
        }
    }
    return true;
}
// !FUNC 0x0042c230 END

// !FUNC 0x0042c290 BEGIN
void CDSView::SetActive(bool active) {
    if (active)
        viewFlags |= Active;
    else
        viewFlags &= ~Active;

    CDSView* child = GetFirstChild();
    while (child) {
        if (child->viewFlags & Visible)
            child->SetActive(active);
        child = child->nextSibling();
    }
}
// !FUNC 0x0042c290 END

// !FUNC 0x0042c3c0 BEGIN
void CDSView::EndModal(ushort result) {
    if (viewFlags & Modal)
        modalResult = result;
}
// !FUNC 0x0042c3c0 END

// !FUNC 0x0042c860 BEGIN
void CDSView::ClaimModalFocusOnPress() {
    if ((viewFlags & (Active | Disabled)) == Active) {
        SetInputChainHead();
        mouseCapture = this;
    }
}
// !FUNC 0x0042c860 END

// !FUNC 0x0042c880 BEGIN
void CDSView::UpdateInputChainOnMouseMove() {
    CDSApp* app = static_cast<CDSApp*>(DAT_004b3b88);
    if (!app)
        return;
    const int* point = app->mousePosition;
    if (HitTest(point) || mouseCapture) {
        ResolveInputChainFromHitTest(point)->SetInputChainHead();
    } else if (DAT_004b3b90) {
        for (CDSView* old = DAT_004b3b90; old; old = old->parent)
            old->LeaveInputChain(point);
        DAT_004b3b90 = 0;
    }
}
// !FUNC 0x0042c880 END

// !FUNC 0x0042c8e0 BEGIN
bool CDSView::AcquireKeyboardFocus() {
    if (!(viewFlags & Focused) && parent) {
        if (parent->AcquireKeyboardFocus() && (options & Focusable) &&
            (viewFlags & (Visible | Disabled)) == Visible &&
            (!parent->focusedChild || parent->focusedChild->ReleaseKeyboardFocus())) {
            viewFlags |= Focused;
            parent->focusedChild = this;
            parent->SendEvent(CDSEventRecord::Broadcast, CDSEventRecord::FocusGained, reinterpret_cast<uint>(this), 0);
            Invalidate(0, false);
            return true;
        }
        return false;
    }
    return options & Focusable ? true : false;
}
// !FUNC 0x0042c8e0 END

// !FUNC 0x0042c960 BEGIN
void CDSView::UpdateFocusOnShow() {
    CDSApp* app = static_cast<CDSApp*>(DAT_004b3b88);
    if (app && !mouseCapture && HitTest(app->mousePosition))
        UpdateInputChainOnMouseMove();
}
// !FUNC 0x0042c960 END

// !FUNC 0x0042c990 BEGIN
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
void CDSView::CDSView_AddChild(CDSView* child, CDSView* anchor) {
    if (child->options & (CenterHorizontally | CenterVertically)) {
        CDSRect::Corner origin = child->bounds.TopLeft();
        CDSRect::Size size = child->bounds.GetSize();
        if (child->options & CenterHorizontally)
            origin.x = (Width() - size.width) / 2;
        if (child->options & CenterVertically)
            origin.y = (Height() - size.height) / 2;
        child->SetPosition(origin.x, origin.y);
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
void CDSView::EnterInputChain(const int* point) {
    viewFlags |= MouseOver;
    if (eventMask & CDSEventRecord::MouseMove)
        OnMouseEnter(point);
}
// !FUNC 0x0042c120 END

// !FUNC 0x0042c140 BEGIN
void CDSView::LeaveInputChain(const int* point) {
    viewFlags &= ~MouseOver;
    if (eventMask & CDSEventRecord::MouseMove)
        OnMouseLeave(point);
}
// !FUNC 0x0042c140 END

// !FUNC 0x0042c1c0 BEGIN
CDSView* CDSView::ResolveInputChainFromHitTest(const int* point) {
    if (mouseCapture)
        return mouseCapture;
    for (CDSView* child = GetLastChild(); child; child = child->previousSibling()) {
        if ((child->viewFlags & (Active | Disabled)) == Active && child->HitTest(point))
            return child->ResolveInputChainFromHitTest(point);
    }
    return this;
}
// !FUNC 0x0042c1c0 END

// !FUNC 0x0042c7f0 BEGIN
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
void CDSView::CDSView_GetParentBounds(CDSRect::Size& minimum, CDSRect::Size& maximum) {
    minimum.width = 0;
    minimum.height = 0;
    CDSView* container = parent;
    if (container) {
        int height = container->Height();
        int width = container->Width();
        maximum.width = width;
        maximum.height = height;
    } else {
        maximum.width = SHRT_MAX;
        maximum.height = SHRT_MAX;
    }
}
// !FUNC 0x0042c430 END

// !FUNC 0x0042c480 BEGIN
void CDSView::CDSView_SetRect(CDSRect* rect) {
    CDSRect::Size delta = {
        rect->right - rect->left - Width(),
        rect->bottom - rect->top - Height()
    };
    bounds = *rect;
    if (viewFlags & Attached)
        UpdateScreenCoordinates(!(delta.width | delta.height));
    CDSView* child = GetFirstChild();
    if (child && (delta.width | delta.height)) {
        CDSRect area(0, 0, 0, 0);
        do {
            child->ComputeAnchoredRect(&area, delta);
            child->AdaptDisplayRect(&area);
            child = child->nextSibling();
        } while (child);
    }
}
// !FUNC 0x0042c480 END

// !FUNC 0x0042c540 BEGIN
void CDSView::AdjustAnchoredEdge(long& edge, int extent, int delta) {
    if (anchors & Proportional) {
        int previous = extent - delta;
        edge = (edge * extent + previous / 2) / previous;
    } else {
        edge += delta;
    }
}
// !FUNC 0x0042c540 END

// !FUNC 0x0042c580 BEGIN
void CDSView::ComputeAnchoredRect(CDSRect* area, const CDSRect::Size& delta) {
    CDSRect::Size size = parent->GetBounds().GetSize();
    *area = bounds;
    if (anchors & AdjustLeft)
        AdjustAnchoredEdge(area->left, size.width, delta.width);
    if (anchors & AdjustRight)
        AdjustAnchoredEdge(area->right, size.width, delta.width);
    if (anchors & AdjustTop)
        AdjustAnchoredEdge(area->top, size.height, delta.height);
    if (anchors & AdjustBottom)
        AdjustAnchoredEdge(area->bottom, size.height, delta.height);
    ClampToParent(*area);
}
// !FUNC 0x0042c580 END

// !FUNC 0x0042c770 BEGIN
void CDSView::CDSApp_BroadcastSyntheticEventToChildren(ushort message, uint first, uint second) {
    CDSEventRecord event;
    event.category = CDSEventRecord::Notify;
    event.message = message;
    event.first = first;
    event.second = second;
    for (CDSView* child = GetFirstChild(); child; child = child->nextSibling())
        child->DispatchEvent(&event);
}
// !FUNC 0x0042c770 END

// !FUNC 0x0042c7d0 BEGIN
void CDSView::CDSApp_RouteSyntheticCloseEvent(ushort message, uint, uint) {
    if (message & CDSEventRecord::CloseMask)
        EndModal(message);
}
// !FUNC 0x0042c7d0 END

// !FUNC 0x0042cae0 BEGIN
bool CDSView::AdaptDisplayRect(CDSRect* rect) {
    ClampToParent(*rect);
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
void CDSView::CDSView_OnMouseUpModalInputRefresh() {
    CDSApp* app = static_cast<CDSApp*>(DAT_004b3b88);
    if (app) {
        mouseCapture = 0;
        if (DAT_004b3b8c && !HitTest(app->mousePosition))
            DAT_004b3b8c->UpdateInputChainOnMouseMove();
    }
}
// !FUNC 0x0042cf60 END

// !FUNC 0x0042cfa0 BEGIN
void CDSView::CDSView_RefreshModalFocusFromChildren() {
    if (mouseCapture == this) {
        CDSView_OnMouseUpModalInputRefresh();
        return;
    }
    for (CDSView* child = GetFirstChild(); child; child = child->nextSibling()) {
        if (child->viewFlags & MouseOver) {
            child->CDSView_RefreshModalFocusFromChildren();
            return;
        }
    }
}
// !FUNC 0x0042cfa0 END

// !FUNC 0x0042cff0 BEGIN
void CDSView::CDSView_TeardownModalFocusChain() {
    if (DAT_004b3b88 && (viewFlags & MouseOver)) {
        if (mouseCapture)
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
void CDSView::GrowBy(int dx, int dy) {
    CDSRect rect = bounds;
    rect.right += dx;
    rect.bottom += dy;
    AdaptDisplayRect(&rect);
}
// !FUNC 0x0042cbb0 END

// !FUNC 0x0042cbf0 BEGIN
void CDSView::SetSize(int width, int height) {
    CDSRect rect(bounds.left, bounds.top, 0, 0);
    rect.BottomRight().Set(rect.left + width, rect.top + height);
    AdaptDisplayRect(&rect);
}
// !FUNC 0x0042cbf0 END

// !FUNC 0x0042cc30 BEGIN
void CDSView::OffsetRectAndAdapt(int dx, int dy) {
    CDSRect rect = bounds;
    rect.Offset(dx, dy);
    AdaptDisplayRect(&rect);
}
// !FUNC 0x0042cc30 END

// !FUNC 0x0042cc80 BEGIN
void CDSView::SetPosition(int x, int y) {
    CDSRect rect = bounds;
    rect.MoveTo(x, y);
    AdaptDisplayRect(&rect);
}
// !FUNC 0x0042cc80 END

// !FUNC 0x0042d040 BEGIN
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
ushort CDSView::CDSView_DoModal(void* owner) {
    if (!DAT_004b3b88)
        return CDSEventRecord::Cancel;

    CDSView* host = static_cast<CDSView*>(owner);
    bool added = false;
    if (host && !parent) {
        if (!(host->viewFlags & Active))
            return CDSEventRecord::Cancel;
        host->CDSView_AddChild(this, 0);
        added = true;
    } else if (parent && !(parent->viewFlags & Active)) {
        return CDSEventRecord::Cancel;
    }

    CDSView* previousModal = DAT_004b3b8c;
    CDSView* previousFocus = parent ? parent->focusedChild : 0;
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
    } while ((options & ValidateOnExit) && !CanLoseFocus(modalResult));
    Invalidate(0, false);
    if (!visible)
        Hide();
    viewFlags &= ~Modal;
    DAT_004b3b8c = previousModal;
    if (previousFocus)
        previousFocus->AcquireKeyboardFocus();
    if (added)
        host->DetachChild(this);
    return modalResult;
}
// !FUNC 0x0042d1a0 END

// !FUNC 0x004028a0 BEGIN
bool CDSView::HitTest(const int* point) {
    int y = point[1];
    int x = point[0];
    return screenBounds.left <= x && screenBounds.top <= y &&
           screenBounds.right > x && screenBounds.bottom > y;
}
// !FUNC 0x004028a0 END

// !FUNC 0x0042c2e0 BEGIN
uint CDSView::GetViewDataSize() {
    uint bytes = 0;
    for (CDSView* child = GetFirstChild(); child; child = child->nextSibling())
        bytes += child->GetViewDataSize();
    return bytes;
}
// !FUNC 0x0042c2e0 END

// !FUNC 0x0042c320 BEGIN
void CDSView::SaveViewData(void* data) {
    uchar* cursor = static_cast<uchar*>(data);
    for (CDSView* child = GetFirstChild(); child; child = child->nextSibling()) {
        child->SaveViewData(cursor);
        cursor += child->GetViewDataSize();
    }
}
// !FUNC 0x0042c320 END

// !FUNC 0x0042c370 BEGIN
void CDSView::LoadViewData(const void* data) {
    const uchar* cursor = static_cast<const uchar*>(data);
    for (CDSView* child = GetFirstChild(); child; child = child->nextSibling()) {
        child->LoadViewData(cursor);
        cursor += child->GetViewDataSize();
    }
}
// !FUNC 0x0042c370 END

// !FUNC 0x0042c3e0 BEGIN
bool CDSView::CanLoseFocus(int reason) {
    for (CDSView* child = GetFirstChild(); child; child = child->nextSibling()) {
        if (!child->CanLoseFocus(reason))
            return false;
    }
    return true;
}
// !FUNC 0x0042c3e0 END

// !FUNC 0x00438f80 BEGIN
void CDSView::OnEvent(ushort, uint, uint) {
}
// !FUNC 0x00438f80 END

// !FUNC 0x0042c700 BEGIN
void CDSView::RefreshInputChainCursor() {
    if (!DAT_004b3b88)
        return;
    CDSView* view = DAT_004b3b90;
    if (!view)
        view = DAT_004b3b88->ResolveInputChainFromHitTest(static_cast<CDSApp*>(DAT_004b3b88)->mousePosition);
    for (; view; view = view->parent) {
        if (view->options & CustomCursor) {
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
void* __cdecl CDSView::CreateObject() {
    return new CDSView;
}
// !FUNC 0x0042ce30 END

