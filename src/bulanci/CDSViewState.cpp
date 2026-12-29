#include "CDSView.h"
#include "CDSApp.h"

void CDSView::ResetViewState() {
    viewFlags = Visible;
    options = 0;
    anchors = 0;
    modalResult = CDSEventRecord::NoCommand;
    reservedViewState = 0;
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

    for (CDSView* child = GetFirstChild(); child; child = child->GetNextSibling())
        if (child->IsVisible())
            child->SetActive(active);
}

bool CDSView::Enable() {
    if (viewFlags & Disabled) {
        viewFlags &= ~Disabled;
        if (viewFlags & Active) {
            UpdateFocusOnShow();
            Invalidate();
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
            Invalidate();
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
            Invalidate();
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
