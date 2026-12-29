#include "CControls.h"
#include "CDSClassRegistry.h"
#include "CDSApp.h"

bool CWindow::OnKeyDown(uchar key, bool systemKey) {
    switch (key) {
    case VK_TAB:
        if (!systemKey && FocusSibling(!(dsApp->GetKeyState(VK_SHIFT) & CDSApp::KeyDown)))
            return true;
        break;
    case VK_ESCAPE:
        if (!systemKey) {
            PostEventIfPresent(this, CDSEventRecord::Command, CDSEventRecord::Cancel, 0, 0);
            return true;
        }
        break;
    }
    bool handled = CDSView::OnKeyDown(key, systemKey);
    if (!handled && key == VK_RETURN && !systemKey &&
        !(dsApp->GetKeyState(VK_CONTROL) & CDSApp::AnyKeyDown)) {
        PostEventIfPresent(this, CDSEventRecord::Broadcast, CDSEventRecord::DefaultAction, 0, 0);
        return true;
    }
    return handled;
}

ClassRegEntry* CWindow::GetObjectClassTable() {
    return &classInfo;
}

CWindow::CWindow(ViewRect rect, bool paintBackground) {
    rect.CopyTo(bounds);
    fillBackground = paintBackground;
    EnableEvents(CDSEventRecord::AllEvents);
    EnableOptions(Focusable);
}

void* __cdecl CWindow::CreateObject() {
    return new CWindow;
}

bool CWindow::FocusSibling(bool forward) {
    CDSView* target = FindNextFocusable(forward);
    if (target)
        return target->AcquireKeyboardFocus();
    return true;
}

ClassRegEntry CWindow::classInfo(ClassId, &CDSView::classInfo, CreateObject);
