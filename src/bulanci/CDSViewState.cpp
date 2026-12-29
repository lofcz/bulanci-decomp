#include "CDSView.h"
#include "CDSApp.h"

void CDSView::ResetViewState() {
    viewFlags = Visible;
    options = 0;
    anchors = 0;
    modalResult = CDSEventRecord::NoCommand;
    reserved = 0;
    focusedChild = NULL;
    parent = NULL;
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
    for (CDSView* child = GetFirstChild(); child; child = child->GetNextSibling())
        child->SetAttached(attached);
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
        child = child->GetNextSibling();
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
