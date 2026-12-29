#include "CTeleportPoint.h"
#include "CBulanek.h"
#include "CGaming.h"
#include "CDSClassRegistry.h"
#include "CDSApp.h"
#include "CDSFlxFile.h"

// !FUNC 0x0047bde0 BEGIN
ClassRegEntry teleportPointClass(CTeleportPoint::ClassId, &animClass, CTeleportPoint::CreateObject);
// !FUNC 0x0047bde0 END

// !FUNC 0x0047e2e0 BEGIN
// !FUNC 0x0047e2e0 END

// !FUNC 0x0041a920 BEGIN
CTeleportPoint::CTeleportPoint() {}
// !FUNC 0x0041a920 END

// !FUNC 0x0041a970 BEGIN
ClassRegEntry* CTeleportPoint::GetObjectClassTable() {
    return &teleportPointClass;
}
// !FUNC 0x0041a970 END

// !FUNC 0x0041bd20 BEGIN
void* __cdecl CTeleportPoint::CreateObject() {
    return new CTeleportPoint;
}
// !FUNC 0x0041bd20 END

// !FUNC 0x0041c9a0 BEGIN
CTeleportPoint::CTeleportPoint(CBulanek* actor, CGaming*, bool center)
    : target(actor), centerOnTarget(center) {
    enum { TeleportSequence = 0x10130, PortalDepth = -11 };
    CDSStreamReference<IDSVideoSource> animation(
        dsApp->resources->GetResource(TeleportSequence, NULL), videoSourceInterface);
    BindSequence(animation);
    SetTrack(0, IDSAnim::PlayOnShow, NULL);
    CDSRect area(0, 0, 0, 0);
    target->GetWorldCollisionRect(&area);
    SetDepthOffset(PortalDepth);
    int dx = (Width() - (area.right - area.left)) / 2;
    int dy = (Height() - (area.bottom - area.top)) / 2;
    if (centerOnTarget) {
        CDSImage::Point origin(area.left - dx, area.top - dy);
        const CDSRect& rect = GetBounds();
        bounds.SetCorner(rect.right - rect.left + origin.x, rect.bottom - rect.top + origin.y);
        bounds.SetOrigin(origin);
        return;
    }
    area.MoveTo(CDSImage::Point(bounds.left + dx, bounds.top + dy));
    collision = area;
    active = true;
}
// !FUNC 0x0041c9a0 END

// !FUNC 0x0041fed0 BEGIN
void CTeleportPoint::OnFrameTime(CDSImage::Raster*, ushort time) {
    if (centerOnTarget) {
        if (time != ODSImage::EndOfTrack || gaming->MissingFlags(Modal))
            return;
        target->FinishTeleport();
    } else if (time == 0) {
        CDSRect destination(0, 0, 0, 0), hitbox(0, 0, 0, 0);
        GetWorldCollisionRect(&destination);
        target->GetWorldCollisionRect(&hitbox);
        int x = target->GetBounds().left - hitbox.left + destination.left;
        int y = target->GetBounds().top - hitbox.top + destination.top;
        active = false;
        target->SetPosition(x, y);
        target->UpdateFacingAxisAfterTeleport();
    }
}
// !FUNC 0x0041fed0 END
