#include "CGameView.h"
#include "CGaming.h"
#include "CDSAllocator.h"
#include "CDSClassRegistry.h"

// !FUNC 0x0047bd50 BEGIN
ClassRegEntry DAT_004b3804(CGameView::ClassId, &DAT_004b3bac, CGameView::CreateObject);
// !FUNC 0x0047bd50 END

// !FUNC 0x0047e2b0 BEGIN
// !FUNC 0x0047e2b0 END

// !FUNC 0x0041ad80 BEGIN

void PauseEntry::Append(CDynPtrArray* entries, Kind kind, void* target) {
    PauseEntry* entry = static_cast<PauseEntry*>(DAT_004b7c94.Allocate(sizeof(PauseEntry)));
    entry->kind = kind;
    entry->target = target;
    entries->Insert(entry, 0, true);
}
// !FUNC 0x0041ad80 END

// !FUNC 0x00419530 BEGIN

bool CGameView::OverlapsEntity(const CGameView* other) const {
    if (other && other->parent)
        return other->bounds.Overlaps(bounds);
    return false;
}
// !FUNC 0x00419530 END

// !FUNC 0x004165b0 BEGIN

void CGameView::PostDetach() {
    PostEvent(CDSEventRecord::Notify, GameEvent::Detach, 0, 0);
}
// !FUNC 0x004165b0 END

// !FUNC 0x00418fe0 BEGIN

void CGameView::SetDepthOffset(int offset) {
    depthOffset = offset;
    depthSorted = true;
    if (gaming && parent)
        gaming->InsertEntityByDepth(this);
}
// !FUNC 0x00418fe0 END

// !FUNC 0x00416f30 BEGIN

ClassRegEntry* CGameView::GetObjectClassTable() {
    return &DAT_004b3804;
}
// !FUNC 0x00416f30 END

// !FUNC 0x00416f50 BEGIN

int CGameView::GetSpatialBucketKey() const {
    return depthOffset + bounds.bottom;
}
// !FUNC 0x00416f50 END

// !FUNC 0x00417210 BEGIN

RECT* CGameView::GetWorldCollisionRect(RECT* result) const {
    if (IsVisible()) {
        collision.CopyTo(*result);
        result->left += bounds.left;
        result->top += bounds.top;
        result->right += bounds.left;
        result->bottom += bounds.top;
    } else {
        result->right = result->left;
    }
    return result;
}
// !FUNC 0x00417210 END

// !FUNC 0x00419010 BEGIN

void CGameView::CDSView_SetRect(CDSRect* rect) {
    if (depthSorted && gaming) {
        int previousDepth = GetSpatialBucketKey();
        CDSView::CDSView_SetRect(rect);
        if (previousDepth != GetSpatialBucketKey())
            gaming->InsertEntityByDepth(this);
    } else {
        CDSView::CDSView_SetRect(rect);
    }
}
// !FUNC 0x00419010 END

// !FUNC 0x0041acf0 BEGIN

void CGameView::OnEvent(ushort message, uint first, uint second) {
    switch (message) {
    case GameEvent::Hit: {
        uchar victim = slot;
        *reinterpret_cast<int*>(second) = gaming->FireSlotPlacedEvent(victim,
            static_cast<uchar>(first >> 8), static_cast<uchar>(first));
        break;
    }
    case GameEvent::Kill:
        gaming->FireSlotDisplacedEvent(slot, static_cast<uchar>(first));
        break;
    case GameEvent::Detach:
        gaming->UnregisterAndRemoveObject(this);
        ReleaseObject();
        break;
    default:
        CDSView::OnEvent(message, first, second);
    }
}
// !FUNC 0x0041acf0 END
