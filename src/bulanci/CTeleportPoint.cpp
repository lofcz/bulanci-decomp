#include "CTeleportPoint.h"
#include "CBulanek.h"
#include "CGaming.h"
#include "CDSClassRegistry.h"
#include "CDSApp.h"
#include "SequenceRef.h"

// !FUNC 0x0047bde0 BEGIN
ClassRegEntry teleportPointClass(0x811, &DAT_004b3768, CTeleportPoint::CreateObject);
// !FUNC 0x0047bde0 END

// !FUNC 0x0047e2e0 BEGIN
// VC8 generates the cleanup for teleportPointClass.
// !FUNC 0x0047e2e0 END

// !FUNC 0x0041a920 BEGIN
/* 41A920-41A965 00045 */
CTeleportPoint::CTeleportPoint() {}
// !FUNC 0x0041a920 END

// !FUNC 0x0041a970 BEGIN
/* 41A970-41A976 00006 */
ClassRegEntry* CTeleportPoint::GetObjectClassTable() {
    return &teleportPointClass;
}
// !FUNC 0x0041a970 END

// !FUNC 0x0041bd20 BEGIN
/* 41BD20-41BD87 00067 */
void* __cdecl CTeleportPoint::CreateObject() {
    return new CTeleportPoint;
}
// !FUNC 0x0041bd20 END

static inline void MoveRectTo(CDSRect& rect, int x, int y) {
    CDSRect::Size size = rect.GetSize();
    rect.SetCorner(x + size.width, y + size.height);
    rect.SetOrigin(x, y);
}

// !FUNC 0x0041c9a0 BEGIN
/* 41C9A0-41CB62 001C2 */
CTeleportPoint::CTeleportPoint(CBulanek* actor, CGaming*, bool center)
    : target(actor), centerOnTarget(center) {
    SequenceRef animation(static_cast<CDSApp*>(DAT_004b3b88)->resources->GetResource(0x10130, 0));
    BindSequence(animation.source);
    SetTrack(0, 1, 0);
    CDSRect area(0, 0, 0, 0);
    target->GetWorldCollisionRect(&area);
    SetDepthOffset(-11);
    CDSRect::Size outer = bounds.GetSize();
    CDSRect::Size inner = area.GetSize();
    int dx = (outer.width - inner.width) / 2;
    int dy = (outer.height - inner.height) / 2;
    if (centerOnTarget) {
        MoveRectTo(bounds, area.left - dx, area.top - dy);
        return;
    }
    MoveRectTo(area, bounds.left + dx, bounds.top + dy);
    collision = area;
    active = 1;
}
// !FUNC 0x0041c9a0 END

// !FUNC 0x0041fed0 BEGIN
/* 41FED0-41FF8E 000BE */
void CTeleportPoint::OnFrameTime(CDSImage::Raster*, uint time) {
    if (centerOnTarget) {
        if (ushort(time) != 0xffff || gaming->MissingFlags(Modal))
            return;
        target->FinishTeleport();
    } else if (ushort(time) == 0) {
        CDSRect destination(0, 0, 0, 0), actor(0, 0, 0, 0);
        GetWorldCollisionRect(&destination);
        target->GetWorldCollisionRect(&actor);
        int x = target->GetBounds().left - actor.left + destination.left;
        int y = target->GetBounds().top - actor.top + destination.top;
        active = 0;
        target->SetPosition(x, y);
        target->UpdateFacingAxisAfterTeleport();
    }
}
// !FUNC 0x0041fed0 END

