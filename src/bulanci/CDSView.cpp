#include "CDSView.h"
#include "CDSApp.h"
#include "CDSClassRegistry.h"
#include <limits.h>

CDSView* CDSView::modalView;
CDSView* CDSView::mouseOverView;
CDSView* CDSView::mouseCapture;
CDSRect CDSView::renderClip;

ClassRegEntry CDSView::classInfo(ClassId, &CDSObject::classInfo, CreateObject);

CDSInterfaceLink CDSView::eventHandlerLink(&classInfo, &IDSEventHandler::interfaceInfo,
    CastClassInterface<CDSView, IDSEventHandler>);

CDSInterfaceLink CDSView::userDataLink(&classInfo, &IDSUserData::interfaceInfo,
    CastClassInterface<CDSView, IDSUserData>);

CDSObject* CDSView::GetOwner() { return this; }
void CDSView::ReleaseObject() { delete this; }
uint CDSView::GetCursor(const IDSImage::Point*) { return NoCursor; }
void CDSView::OnShow(uchar) {}
void CDSView::OnMouseMove(const IDSImage::Point*) {}
void CDSView::OnMouseEnter(const IDSImage::Point*) {}
void CDSView::OnMouseLeave(const IDSImage::Point*) {}
void CDSView::OnMouseUp(const IDSImage::Point*, ushort) {}
void CDSView::OnDoubleClick(const IDSImage::Point*, ushort) {}

void CDSView::ResetViewState() {
    viewFlags = Visible;
    options = 0;
    anchors = 0;
    modalResult = CDSEventRecord::NoCommand;
    reserved = 0;
    focusedChild = NULL;
    parent = NULL;
}

ClassRegEntry* CDSView::GetObjectClassTable() {
    return &classInfo;
}

void CDSView::HandleEvent(CDSEventRecord* event) {
    switch (event->category) {
    case CDSEventRecord::Command:
        OnCommand(event->message, event->first, event->second);
        break;
    case CDSEventRecord::Notify:
        OnEvent(event->message, event->first, event->second);
        break;
    case CDSEventRecord::Broadcast:
        OnBroadcast(event->message, event->first, event->second);
        break;
    }
}

bool CDSView::OnKeyDown(uchar key, bool systemKey) {
    if (focusedChild && focusedChild->AcceptsEvent(CDSEventRecord::KeyDown))
        return focusedChild->OnKeyDown(key, systemKey);
    return false;
}

bool CDSView::OnKeyUp(uchar key, bool systemKey) {
    if (focusedChild && focusedChild->AcceptsEvent(CDSEventRecord::KeyUp))
        return focusedChild->OnKeyUp(key, systemKey);
    return false;
}

bool CDSView::OnChar(uchar character) {
    if (focusedChild && focusedChild->AcceptsEvent(CDSEventRecord::Character))
        return focusedChild->OnChar(character);
    return false;
}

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

CDSView::~CDSView() {
    if (mouseOverView == this)
        mouseOverView = NULL;
    ClearAllChildren();
}

void CDSView::OnMouseDown(const IDSImage::Point*, ushort) {
    AcquireKeyboardFocus();
}

void CDSView::SetAttached(bool attached) {
    if (attached) {
        if (!(viewFlags & Attached))
            OnShow(true);
        viewFlags |= Attached;
    } else {
        if (viewFlags & Attached)
            OnShow(false);
        viewFlags &= ~Attached;
    }
    for (CDSView* child = GetFirstChild(); child; child = child->nextSibling())
        child->SetAttached(attached);
}

void CDSView::UpdateScreenCoordinates(bool recursive) {
    if (!dsApp)
        return;
    screenBounds = bounds;
    if (parent)
        screenBounds.OffsetByOrigin(parent->screenBounds);
    if (recursive) {
        for (CDSView* child = GetFirstChild(); child; child = child->nextSibling())
            child->UpdateScreenCoordinates(true);
    }
}

void CDSView::AddChildInternal(CDSView* child, CDSView* anchor) {
    child->parent = this;
    children.InsertBefore(child, anchor);
    if (viewFlags & Attached) {
        child->SetAttached(true);
        child->UpdateScreenCoordinates(true);
    }
}

void CDSView::DetachChildInternal(CDSView* child) {
    if (child->viewFlags & Attached)
        child->SetAttached(false);
    children.RemoveListNode(child, false);
    if (child == focusedChild)
        focusedChild = NULL;
    child->parent = NULL;
}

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

CDSView* CDSView::FindNextFocusable(bool forward) {
    CDSView* current = focusedChild;
    if (!current) {
        current = forward ? GetLastChild() : GetFirstChild();
        if (!current)
            return NULL;
    }
    CDSView* start = current;
    do {
        current = static_cast<CDSView*>(forward ? current->next : current->previous);
        if ((current->options & Focusable) && (current->viewFlags & (Visible | Disabled)) == Visible)
            break;
    } while (start != current);
    return current == start ? NULL : current;
}

void CDSView::ClearAllChildren() {
    while (CDSView* child = GetFirstChild()) {
        DetachChildInternal(child);
        child->ReleaseObject();
    }
}

void CDSView::MoveAfter(CDSView* anchor) {
    parent->children.MoveAfter(this, anchor);
    Invalidate(NULL, false);
}

void CDSView::MoveBefore(CDSView* anchor) {
    parent->children.MoveBefore(this, anchor);
    Invalidate(NULL, false);
}

bool CDSView::ReleaseKeyboardFocus() {
    if (viewFlags & Focused) {
        if ((options & ValidateOnExit) && !CanLoseFocus(CDSEventRecord::ValidateFocus))
            return false;
        viewFlags &= ~Focused;
        if (parent) {
            parent->focusedChild = NULL;
            parent->SendEvent(CDSEventRecord::Broadcast, CDSEventRecord::FocusLost, CDSEventRecord::SenderData(this), 0);
            Invalidate(NULL, false);
        }
    }
    return true;
}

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

void CDSView::EndModal(ushort result) {
    if (viewFlags & Modal)
        modalResult = result;
}

void CDSView::CaptureMouse() {
    if ((viewFlags & (Active | Disabled)) == Active) {
        SetInputChainHead();
        mouseCapture = this;
    }
}

void CDSView::UpdateInputChainOnMouseMove() {
    CDSApp* app = dsApp;
    if (!app)
        return;
    const IDSImage::Point* point = app->GetMousePosition();
    if (HitTest(point) || mouseCapture) {
        ResolveInputChainFromHitTest(point)->SetInputChainHead();
    } else if (mouseOverView) {
        for (CDSView* old = mouseOverView; old; old = old->parent)
            old->LeaveInputChain(point);
        mouseOverView = NULL;
    }
}

bool CDSView::AcquireKeyboardFocus() {
    if (!(viewFlags & Focused) && parent) {
        if (parent->AcquireKeyboardFocus() && (options & Focusable) &&
            (viewFlags & (Visible | Disabled)) == Visible &&
            (!parent->focusedChild || parent->focusedChild->ReleaseKeyboardFocus())) {
            viewFlags |= Focused;
            parent->focusedChild = this;
            parent->SendEvent(CDSEventRecord::Broadcast, CDSEventRecord::FocusGained, CDSEventRecord::SenderData(this), 0);
            Invalidate(NULL, false);
            return true;
        }
        return false;
    }
    return options & Focusable ? true : false;
}

void CDSView::UpdateFocusOnShow() {
    CDSApp* app = dsApp;
    if (app && !mouseCapture && HitTest(app->GetMousePosition()))
        UpdateInputChainOnMouseMove();
}

void CDSView::Show() {
    if (!(viewFlags & Visible)) {
        viewFlags |= Visible;
        if (dsApp && ((parent && (parent->viewFlags & Active)) || dsApp == this)) {
            SetActive(true);
            if (!(viewFlags & Disabled))
                UpdateFocusOnShow();
            Invalidate(NULL, false);
        }
    }
}

bool CDSView::Enable() {
    if (viewFlags & Disabled) {
        viewFlags &= ~Disabled;
        if (viewFlags & Active) {
            UpdateFocusOnShow();
            Invalidate(NULL, false);
        }
        return true;
    }
    return false;
}

void CDSView::AddChild(CDSView* child, CDSView* anchor) {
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

void CDSView::EnterInputChain(const IDSImage::Point* point) {
    viewFlags |= MouseOver;
    if (AcceptsEvent(CDSEventRecord::MouseMove))
        OnMouseEnter(point);
}

void CDSView::LeaveInputChain(const IDSImage::Point* point) {
    viewFlags &= ~MouseOver;
    if (AcceptsEvent(CDSEventRecord::MouseMove))
        OnMouseLeave(point);
}

CDSView* CDSView::ResolveInputChainFromHitTest(const IDSImage::Point* point) {
    if (mouseCapture)
        return mouseCapture;
    for (CDSView* child = GetLastChild(); child; child = child->previousSibling()) {
        if ((child->viewFlags & (Active | Disabled)) == Active && child->HitTest(point))
            return child->ResolveInputChainFromHitTest(point);
    }
    return this;
}

void CDSView::SetInputChainHead() {
    if (!dsApp)
        return;
    if (mouseOverView != this) {
        CDSView* old = mouseOverView;
        const IDSImage::Point* point = dsApp->GetMousePosition();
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
        mouseOverView = this;
    }
    RefreshInputChainCursor();
}

void CDSView::GetSizeLimits(CDSRect::Size& minimum, CDSRect::Size& maximum) {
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

void CDSView::SetBounds(CDSRect* rect) {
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

void CDSView::AdjustAnchoredEdge(long& edge, int extent, int delta) {
    if (anchors & Proportional) {
        int previous = extent - delta;
        edge = (edge * extent + previous / 2) / previous;
    } else {
        edge += delta;
    }
}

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

void CDSView::OnBroadcast(ushort message, uint first, uint second) {
    CDSEventRecord event;
    event.category = CDSEventRecord::Notify;
    event.message = message;
    event.first = first;
    event.second = second;
    for (CDSView* child = GetFirstChild(); child; child = child->nextSibling())
        child->DispatchEvent(&event);
}

void CDSView::OnCommand(ushort message, uint, uint) {
    if (message & CDSEventRecord::CloseMask)
        EndModal(message);
}

bool CDSView::AdaptDisplayRect(CDSRect* rect) {
    ClampToParent(*rect);
    if (!(*rect == bounds)) {
        bool active = (viewFlags & Active) != 0;
        if (active) {
            Invalidate(NULL, false);
            SetActive(false);
        }
        SetBounds(rect);
        if (active) {
            SetActive(true);
            Invalidate(NULL, false);
            if (modalView)
                modalView->UpdateInputChainOnMouseMove();
        }
        return true;
    }
    return false;
}

void CDSView::Render() {
    CDSView* child = GetFirstChild();
    if (child) {
        IDSImage* image = dsApp->GetBackBuffer();
        CDSRect& clip = image->clip;
        CDSRect savedClip(0, 0, 0, 0);
        savedClip = clip;
        CDSRect savedArea = renderClip;
        do {
            if (child->viewFlags & Active) {
                renderClip.Intersect(child->screenBounds);
                if (!renderClip.IsEmpty()) {
                    image->ResetClip();
                    clip.Intersect(renderClip);
                    child->Render();
                }
                renderClip = savedArea;
            }
            child = child->nextSibling();
        } while (child);
        image->ResetClip();
        clip.Intersect(savedClip);
    }
}

void CDSView::ReleaseMouseCapture() {
    CDSApp* app = dsApp;
    if (app) {
        mouseCapture = NULL;
        if (modalView && !HitTest(app->GetMousePosition()))
            modalView->UpdateInputChainOnMouseMove();
    }
}

void CDSView::ReleaseChildCapture() {
    if (mouseCapture == this) {
        ReleaseMouseCapture();
        return;
    }
    for (CDSView* child = GetFirstChild(); child; child = child->nextSibling()) {
        if (child->viewFlags & MouseOver) {
            child->ReleaseChildCapture();
            return;
        }
    }
}

void CDSView::UpdateMouseAfterHide() {
    if (dsApp && (viewFlags & MouseOver)) {
        if (mouseCapture)
            ReleaseChildCapture();
        if (modalView) {
            const IDSImage::Point* point = dsApp->GetMousePosition();
            if (HitTest(point))
                modalView->UpdateInputChainOnMouseMove();
        }
    }
}

void CDSView::GrowBy(int dx, int dy) {
    CDSRect rect = bounds;
    rect.right += dx;
    rect.bottom += dy;
    AdaptDisplayRect(&rect);
}

void CDSView::SetSize(int width, int height) {
    CDSRect rect(bounds.left, bounds.top, 0, 0);
    rect.BottomRight().Set(rect.left + width, rect.top + height);
    AdaptDisplayRect(&rect);
}

void CDSView::OffsetRectAndAdapt(int dx, int dy) {
    CDSRect rect = bounds;
    rect.Offset(dx, dy);
    AdaptDisplayRect(&rect);
}

void CDSView::SetPosition(int x, int y) {
    CDSRect rect = bounds;
    rect.MoveTo(x, y);
    AdaptDisplayRect(&rect);
}

void CDSView::Hide() {
    if (viewFlags & Visible) {
        viewFlags &= ~Visible;
        if (viewFlags & Active) {
            SetActive(false);
            UpdateMouseAfterHide();
            Invalidate(NULL, true);
        }
    }
}

bool CDSView::Disable() {
    if (!(viewFlags & Disabled)) {
        viewFlags |= Disabled;
        if (viewFlags & Active) {
            UpdateMouseAfterHide();
            Invalidate(NULL, false);
        }
        return true;
    }
    return false;
}

ushort CDSView::DoModal(CDSView* host) {
    if (!dsApp)
        return CDSEventRecord::Cancel;

    bool added = false;
    if (host && !parent) {
        if (!(host->viewFlags & Active))
            return CDSEventRecord::Cancel;
        host->AddChild(this);
        added = true;
    } else if (parent && !(parent->viewFlags & Active)) {
        return CDSEventRecord::Cancel;
    }

    CDSView* previousModal = modalView;
    CDSView* previousFocus = parent ? parent->focusedChild : NULL;
    bool visible = IsVisible();
    modalView = this;
    AcquireKeyboardFocus();
    viewFlags |= Modal;
    if (!visible)
        Show();
    Invalidate(NULL, false);
    do {
        modalResult = CDSEventRecord::NoCommand;
        while (modalResult == CDSEventRecord::NoCommand)
            dsApp->PumpTick();
    } while ((options & ValidateOnExit) && !CanLoseFocus(modalResult));
    Invalidate(NULL, false);
    if (!visible)
        Hide();
    viewFlags &= ~Modal;
    modalView = previousModal;
    if (previousFocus)
        previousFocus->AcquireKeyboardFocus();
    if (added)
        host->DetachChild(this);
    return modalResult;
}

bool CDSView::HitTest(const IDSImage::Point* point) {
    int y = point->y;
    int x = point->x;
    return screenBounds.left <= x && screenBounds.top <= y &&
           screenBounds.right > x && screenBounds.bottom > y;
}

uint CDSView::GetViewDataSize() {
    uint bytes = 0;
    for (CDSView* child = GetFirstChild(); child; child = child->nextSibling())
        bytes += child->GetViewDataSize();
    return bytes;
}

void CDSView::SaveViewData(void* data) {
    uchar* cursor = static_cast<uchar*>(data);
    for (CDSView* child = GetFirstChild(); child; child = child->nextSibling()) {
        child->SaveViewData(cursor);
        cursor += child->GetViewDataSize();
    }
}

void CDSView::LoadViewData(const void* data) {
    const uchar* cursor = static_cast<const uchar*>(data);
    for (CDSView* child = GetFirstChild(); child; child = child->nextSibling()) {
        child->LoadViewData(cursor);
        cursor += child->GetViewDataSize();
    }
}

bool CDSView::CanLoseFocus(int reason) {
    for (CDSView* child = GetFirstChild(); child; child = child->nextSibling()) {
        if (!child->CanLoseFocus(reason))
            return false;
    }
    return true;
}

void CDSView::OnEvent(ushort, uint, uint) {
}

void CDSView::RefreshInputChainCursor() {
    if (!dsApp)
        return;
    CDSView* view = mouseOverView;
    if (!view)
        view = dsApp->ResolveInputChainFromHitTest(dsApp->GetMousePosition());
    for (; view; view = view->parent) {
        if (view->options & CustomCursor) {
            uint index = view->GetCursor(dsApp->GetMousePosition());
            if (index != NoCursor) {
                dsApp->SetMouseIndex(index);
                return;
            }
        }
    }
    dsApp->SetMouseIndex(NoCursor);
}

void* __cdecl CDSView::CreateObject() {
    return new CDSView;
}
