#include "CGameView.h"
#include "CGaming.h"
#include "CDSAllocator.h"
#include "CDSClassRegistry.h"

ClassRegEntry gameViewClass(CGameView::ClassId, &viewClass, CGameView::CreateObject);

void PauseEntry::Append(CDynPtrArray* entries, Kind kind, void* target) {
    PauseEntry* entry = static_cast<PauseEntry*>(dsAllocator.Allocate(sizeof(PauseEntry)));
    entry->kind = kind;
    entry->target = target;
    entries->Insert(entry, NULL, true);
}

bool CGameView::OverlapsEntity(const CGameView* other) const {
    if (other && other->parent)
        return other->bounds.Overlaps(bounds);
    return false;
}

void CGameView::PostDetach() {
    PostEvent(CDSEventRecord::Notify, GameEvent::Detach, 0, 0);
}

void CGameView::SetDepthOffset(int offset) {
    depthOffset = offset;
    depthSorted = true;
    if (gaming && parent)
        gaming->InsertEntityByDepth(this);
}

ClassRegEntry* CGameView::GetObjectClassTable() {
    return &gameViewClass;
}

int CGameView::GetSpatialBucketKey() const {
    return depthOffset + bounds.bottom;
}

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

void CGameView::OnEvent(ushort message, uint first, uint second) {
    switch (message) {
    case GameEvent::Hit: {
        uchar victim = slot;
        uchar attacker = static_cast<uchar>(first >> 8);
        uchar direction = static_cast<uchar>(first);
        int& credit = *reinterpret_cast<int*>(second);
        credit = gaming->FireSlotPlacedEvent(victim, attacker, direction);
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
