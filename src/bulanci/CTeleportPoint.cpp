#include "CTeleportPoint.h"
#include "GameResource.h"
#include "CBulanek.h"
#include "CGaming.h"
#include "CDSClassRegistry.h"
#include "CDSApp.h"
#include "IDSVideoSource.h"

ClassRegEntry CTeleportPoint::classInfo(ClassId, &CAnim::classInfo, CreateObject);

CTeleportPoint::CTeleportPoint() {}

ClassRegEntry* CTeleportPoint::GetObjectClassTable() {
    return &classInfo;
}

void* __cdecl CTeleportPoint::CreateObject() {
    return new CTeleportPoint;
}

CTeleportPoint::CTeleportPoint(CBulanek* actor, CGaming*, bool center)
    : target(actor), centerOnTarget(center) {
    enum { PortalDepth = -11 };
    CDSReference<IDSVideoSource> animation(
        dsApp->resources->GetResource(GameResource::TeleportSequence, NULL), IDSVideoSource::interfaceInfo);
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

void CTeleportPoint::OnFrameMarker(CDSImage::Raster*, ushort marker) {
    if (centerOnTarget) {
        if (marker != ODSImage::EndOfTrack || gaming->MissingFlags(Modal))
            return;
        target->FinishTeleport();
    } else if (marker == FirstMarker) {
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
