#include "CGameView.h"
#include "CGaming.h"
#include "CDSAllocator.h"
#include "CDSClassRegistry.h"

// !FUNC 0x0047bd50 BEGIN
ClassRegEntry DAT_004b3804(0x801, &DAT_004b3bac, CGameView::CreateObject);
// !FUNC 0x0047bd50 END

// !FUNC 0x0047e2b0 BEGIN
// VC8 generates the exit callback for the game view class.
// !FUNC 0x0047e2b0 END

// !FUNC 0x0041ad80 BEGIN
/* 41AD80-41ADA8 00028 */
void PauseEntry::Append(CDynPtrArray* entries, Kind kind, void* target) {
    PauseEntry* entry = static_cast<PauseEntry*>(DAT_004b7c94.Allocate(sizeof(PauseEntry)));
    entry->kind = kind;
    entry->target = target;
    entries->Insert(entry, 0, true);
}
// !FUNC 0x0041ad80 END

// !FUNC 0x00419530 BEGIN
/* 419530-419552 00022 */
bool CGameView::OverlapsEntity(const CGameView* other) const {
    if (other && other->parent)
        return other->bounds.Overlaps(bounds);
    return false;
}
// !FUNC 0x00419530 END

// !FUNC 0x004165b0 BEGIN
/* 4165B0-4165C7 00017 */
void CGameView::PostDetach() {
    PostEvent(0x200, 0xf9, 0, 0);
}
// !FUNC 0x004165b0 END

// !FUNC 0x00418fe0 BEGIN
/* 418FE0-419009 00029 */
void CGameView::SetDepthOffset(int offset) {
    depthOffset = offset;
    state68 = 1;
    if (gaming && parent)
        gaming->InsertEntityByDepth(this);
}
// !FUNC 0x00418fe0 END

// !FUNC 0x00416f30 BEGIN
/* 416F30-416F36 00006 */
char** CGameView::GetObjectClassTable() {
    return reinterpret_cast<char**>(&DAT_004b3804);
}
// !FUNC 0x00416f30 END

// !FUNC 0x00416f50 BEGIN
/* 416F50-416F57 00007 */
int CGameView::GetSpatialBucketKey() const {
    return depthOffset + bounds.bottom;
}
// !FUNC 0x00416f50 END

// !FUNC 0x00417210 BEGIN
/* 417210-417256 00046 */
RECT* CGameView::GetWorldCollisionRect(RECT* result) const {
    if (viewFlags & 1) {
        collision.CopyTo(*result);
        result->left += bounds.left;
        result->top += bounds.top;
        result->right += bounds.left;
        result->bottom += bounds.top;
    } else {
        // A hidden view signals an empty rectangle by collapsing its width.
        result->right = result->left;
    }
    return result;
}
// !FUNC 0x00417210 END


// !FUNC 0x00419010 BEGIN
/* 419010-419066 00056 */
void CGameView::CDSView_SetRect(CDSRect* rect) {
    if (state68 && gaming) {
        int key = GetSpatialBucketKey();
        CDSView::CDSView_SetRect(rect);
        if (key != GetSpatialBucketKey())
            gaming->InsertEntityByDepth(this);
    } else {
        CDSView::CDSView_SetRect(rect);
    }
}
// !FUNC 0x00419010 END

// !FUNC 0x0041acf0 BEGIN
/* 41ACF0-41AD7D 0008D */
void CGameView::OnEvent(ushort message, uint first, uint second) {
    switch (message) {
    case 0xd7: {
        uchar index = slot;
        *reinterpret_cast<int*>(second) = gaming->FireSlotPlacedEvent(index,
            static_cast<uchar>(first >> 8), static_cast<uchar>(first));
        break;
    }
    case 0xd8:
        gaming->FireSlotDisplacedEvent(slot, static_cast<uchar>(first));
        break;
    case 0xf9:
        gaming->UnregisterAndRemoveObject(this);
        ReleaseObject();
        break;
    default:
        CDSView::OnEvent(message, first, second);
    }
}
// !FUNC 0x0041acf0 END
