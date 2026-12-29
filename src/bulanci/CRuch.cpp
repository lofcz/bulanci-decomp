#include "CRuch.h"
#include "CDSClassRegistry.h"
#include "CDSApp.h"
#include <stdlib.h>

enum { MaxPauseMs = 4000, ShowTimeMs = 100, ScratchColor = 0x3f3f3f, Opaque = 0xffffff };

static inline int RandomBelow(int limit) {
    return rand() * limit / (RAND_MAX + 1);
}

// !FUNC 0x0047c0e0 BEGIN
ClassRegEntry ruchClass(CRuch::ClassId, &DAT_004b3bac, CRuch::CreateObject);
// !FUNC 0x0047c0e0 END

// !FUNC 0x0047e400 BEGIN
// !FUNC 0x0047e400 END

// !FUNC 0x0047c110 BEGIN
CDSInterfaceLink ruchUpdated(&ruchClass, &DAT_004b7c40,
    CastClassInterface<CRuch, IDSUpdated>);
// !FUNC 0x0047c110 END

// !FUNC 0x0047e410 BEGIN
// !FUNC 0x0047e410 END

// !FUNC 0x00423c20 BEGIN
CRuch::CRuch() {
    const RECT& viewport = DAT_004b3b88->GetBounds();
    int width = viewport.right - viewport.left;
    int height = viewport.bottom - viewport.top;
    int x = RandomBelow(width);
    bounds.left = x;
    bounds.top = 0;
    bounds.right = x + 1;
    bounds.bottom = height;
    Hide();
    Scheduler_RegisterEventSlot(0, RandomBelow(MaxPauseMs + 1),
                                EventSlot::TrackTime | EventSlot::Repeat);
}
// !FUNC 0x00423c20 END

// !FUNC 0x00423d00 BEGIN
ClassRegEntry* CRuch::GetObjectClassTable() {
    return &ruchClass;
}
// !FUNC 0x00423d00 END

// !FUNC 0x00423d10 BEGIN
// !FUNC 0x00423d10 END

// !FUNC 0x00423d70 BEGIN
// !FUNC 0x00423d70 END

// !FUNC 0x00423d80 BEGIN
// !FUNC 0x00423d80 END

// !FUNC 0x00423d90 BEGIN
// !FUNC 0x00423d90 END

// !FUNC 0x00423da0 BEGIN
// !FUNC 0x00423da0 END

// !FUNC 0x00423dc0 BEGIN
// !FUNC 0x00423dc0 END

// !FUNC 0x00423de0 BEGIN
void CRuch::OnTimer(uint) {
    if (viewFlags & Visible) {
        Scheduler_SetEventDelayMs(0, RandomBelow(MaxPauseMs + 1));
        Hide();
        int lastColumn = DAT_004b3b88->Width() - 1;
        SetPosition(RandomBelow(lastColumn + 1), 0);
    } else {
        Scheduler_SetEventDelayMs(0, ShowTimeMs);
        Show();
    }
}
// !FUNC 0x00423de0 END

// !FUNC 0x00423e60 BEGIN
void CRuch::Render() {
    static_cast<CDSApp*>(DAT_004b3b88)->GetBackBuffer()->DrawVerticalLine(
        screenBounds.left, screenBounds.top, screenBounds.bottom, ScratchColor, Opaque);
}
// !FUNC 0x00423e60 END

// !FUNC 0x00423ea0 BEGIN
void CRuch::SetEnabled(bool enabled) {
    if (enabled) {
        if (Scheduler_GetEventSlot(0)->flags & EventSlot::Suspended)
            Scheduler_ResumeSlot(0, -1);
    } else {
        Hide();
        if (!(Scheduler_GetEventSlot(0)->flags & EventSlot::Suspended))
            Scheduler_SuspendSlot(0);
    }
}
// !FUNC 0x00423ea0 END

// !FUNC 0x00424430 BEGIN
void* CRuch::CreateObject() {
    return new CRuch;
}
// !FUNC 0x00424430 END
