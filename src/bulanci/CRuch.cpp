#include "CRuch.h"
#include "CDSClassRegistry.h"
#include "CDSApp.h"
#include <stdlib.h>

enum { ScratchTimer = 0, MaxPauseMs = 4000, ShowTimeMs = 100, ScratchColor = 0x3f3f3f };

static inline int RandomBelow(int limit) {
    return rand() * limit / (RAND_MAX + 1);
}

ClassRegEntry CRuch::classInfo(ClassId, &CDSView::classInfo, CreateObject);

CDSInterfaceLink CRuch::updatedLink(&classInfo, &IDSUpdated::interfaceInfo,
    CastClassInterface<CRuch, IDSUpdated>);

CRuch::CRuch() {
    int width = dsApp->Width();
    int height = dsApp->Height();
    int x = RandomBelow(width);
    bounds.left = x;
    bounds.top = 0;
    bounds.right = x + 1;
    bounds.bottom = height;
    Hide();
    RegisterEventSlot(ScratchTimer, RandomBelow(MaxPauseMs + 1),
                                EventSlot::TrackTime | EventSlot::Repeat);
}

ClassRegEntry* CRuch::GetObjectClassTable() {
    return &classInfo;
}

void CRuch::OnTimer(uint) {
    if (viewFlags & Visible) {
        SetEventDelayMs(ScratchTimer, RandomBelow(MaxPauseMs + 1));
        Hide();
        int lastColumn = dsApp->Width() - 1;
        SetPosition(RandomBelow(lastColumn + 1), 0);
    } else {
        SetEventDelayMs(ScratchTimer, ShowTimeMs);
        Show();
    }
}

void CRuch::Render() {
    dsApp->GetBackBuffer()->DrawVerticalLine(
        screenBounds.left, screenBounds.top, screenBounds.bottom, ScratchColor, CDSRasterBlit::FullOpacity);
}

void CRuch::SetEnabled(bool enabled) {
    if (enabled) {
        if (GetEventSlot(ScratchTimer)->IsSuspended())
            ResumeSlot(ScratchTimer, EventSlot::Now);
    } else {
        Hide();
        if (!GetEventSlot(ScratchTimer)->IsSuspended())
            SuspendSlot(ScratchTimer);
    }
}

void* CRuch::CreateObject() {
    return new CRuch;
}
