#include "CMina.h"
#include "GameResource.h"
#include "CDSClassRegistry.h"
#include "CBulanek.h"
#include "CExplosion.h"
#include "CGaming.h"
#include "CDSApp.h"
#include "IDSVideoSource.h"
#include "GameEvent.h"

enum { MineDepth = -14, ArmTimer = 0, TriggerMargin = 10, ArmingDelayMs = 2000 };

static const CDSRect::Corner mineOffsets[GameDirection::Count] = {
    {-3, 44}, {27, 33}, {4, 19}, {23, 49}
};

ClassRegEntry CMina::classInfo(ClassId, &CAnim::classInfo, CreateObject);

CDSInterfaceLink CMina::updatedLink(&classInfo, &IDSUpdated::interfaceInfo,
    CastClassInterface<CMina, IDSUpdated>);

void CMina::OnShow(uchar shown) {
    CDSView::OnShow(shown);
    IDSAnim::OnShow(shown);
    if (shown)
        RegisterEventSlot(ArmTimer, ArmingDelayMs, EventSlot::TrackTime);
}

CMina::CMina() {}

ClassRegEntry* CMina::GetObjectClassTable() {
    return &classInfo;
}

void CMina::QueuePlayback(CDynPtrArray* entries) {
    CAnim::QueuePlayback(entries);
    if (!GetEventSlot(ArmTimer)->IsSuspended())
        PauseEntry::Append(entries, PauseEntry::Timer, GetEventSlot(ArmTimer));
}

void* CMina::CreateObject() {
    return new CMina;
}

CMina::~CMina() {
    if (zone)
        zoneManager->ReleaseDangerZoneNode(zone);
}

void CMina::OnTimer(uint) {
    armed = true;
    const CDSRect& mineBounds = bounds;
    CDSRect area = mineBounds;
    area.left -= TriggerMargin;
    area.top -= TriggerMargin;
    area.right += TriggerMargin;
    area.bottom += TriggerMargin;
    zone = zoneManager->AppendDangerZoneNode(0, &area,
        DangerZoneNode::IncludeInvisible | DangerZoneNode::IncludeOpponents, this);
}

CMina::CMina(CBulanek* owner) {
    EnableEvents(CDSEventRecord::Notify);
    placedBy = owner;
    zone = NULL;
    armed = false;
    zoneManager = owner->GetGaming();
    const uchar facing = static_cast<uchar>(owner->GetFacing());
    CDSImage::Point point(mineOffsets[facing].x, mineOffsets[facing].y);
    point.x += owner->GetBounds().left;
    point.y += owner->GetBounds().top;
    bounds.SetOrigin(point);
    CDSReference<IDSVideoSource> sequence(
        dsApp->resources->GetResource(GameResource::MineSequence, NULL), IDSVideoSource::interfaceInfo);
    BindSequence(sequence);
    SetTrack(0, IDSAnim::PlayOnShow, NULL);
    SetDepthOffset(MineDepth);
}

CMina::CMina(CGaming* gaming, int x, int y) {
    EnableEvents(CDSEventRecord::Notify);
    zoneManager = gaming;
    placedBy = NULL;
    zone = NULL;
    armed = false;

    CDSObject* resource = dsApp->resources->GetResource(GameResource::MineSequence, NULL);
    CDSReference<IDSVideoSource> sequence(resource, IDSVideoSource::interfaceInfo);
    const IDSImage::Point& dimensions = sequence->dimensions;
    CDSImage::Point origin(x - dimensions.x / 2, y - dimensions.y - 2);
    bounds.SetOrigin(origin);
    BindSequence(sequence);
    SetTrack(0, IDSAnim::PlayOnShow, NULL);
    SetDepthOffset(MineDepth);
}

bool CMina::ExplodeMine() {
    if (!armed)
        return false;
    armed = false;
    Hide();
    PostDetach();
    uchar ownerSlot = GameSlot::None;
    if (placedBy)
        ownerSlot = placedBy->GetSlot();
    zoneManager->AddEntity(new CExplosion(&bounds, ownerSlot), GameLayer::ByDepth);
    return true;
}

void CMina::OnEvent(ushort message, uint first, uint second) {
    switch (message) {
    case GameEvent::EnterZone:
        ExplodeMine();
        break;
    case GameEvent::LeaveZone:
        break;
    default:
        CGameView::OnEvent(message, first, second);
    }
}
