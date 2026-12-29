#include "CMina.h"
#include "CDSClassRegistry.h"
#include "CBulanek.h"
#include "CExplosion.h"
#include "CGaming.h"
#include "CDSApp.h"
#include "CDSFlxFile.h"
#include "GameEvent.h"

enum { MineSequence = 0x100b1, MineDepth = -14, ArmTimer = 0, TriggerMargin = 10, ArmingDelayMs = 2000 };

static const CDSRect::Corner mineOffsets[GameDirection::Count] = {
    {-3, 44}, {27, 33}, {4, 19}, {23, 49}
};

// !FUNC 0x0047be10 BEGIN
ClassRegEntry mineClass(CMina::ClassId, &animClass, CMina::CreateObject);
// !FUNC 0x0047be10 END

// !FUNC 0x0047e2f0 BEGIN
// !FUNC 0x0047e2f0 END

// !FUNC 0x0047be40 BEGIN
CDSInterfaceLink mineUpdated(&mineClass, &updatedInterface,
    CastClassInterface<CMina, IDSUpdated>);
// !FUNC 0x0047be40 END

// !FUNC 0x00416570 BEGIN
// !FUNC 0x00416570 END

// !FUNC 0x0047e300 BEGIN
// !FUNC 0x0047e300 END

// !FUNC 0x00416790 BEGIN
void CMina::OnShow(uchar shown) {
    CDSView::OnShow(shown);
    IDSAnim::OnShow(shown);
    if (shown)
        Scheduler_RegisterEventSlot(ArmTimer, ArmingDelayMs, EventSlot::TrackTime);
}
// !FUNC 0x00416790 END

// !FUNC 0x0041a990 BEGIN
CMina::CMina() {}
// !FUNC 0x0041a990 END

// !FUNC 0x0041aa30 BEGIN
ClassRegEntry* CMina::GetObjectClassTable() {
    return &mineClass;
}
// !FUNC 0x0041aa30 END

// !FUNC 0x0041aa50 BEGIN
// !FUNC 0x0041aa50 END

// !FUNC 0x0041aa60 BEGIN
// !FUNC 0x0041aa60 END

// !FUNC 0x0041aa70 BEGIN
// !FUNC 0x0041aa70 END

// !FUNC 0x0041aa80 BEGIN
// !FUNC 0x0041aa80 END

// !FUNC 0x0041aa90 BEGIN
// !FUNC 0x0041aa90 END

// !FUNC 0x0041aaa0 BEGIN
// !FUNC 0x0041aaa0 END

// !FUNC 0x0041aab0 BEGIN
// !FUNC 0x0041aab0 END

// !FUNC 0x0041aac0 BEGIN
// !FUNC 0x0041aac0 END

// !FUNC 0x0041b210 BEGIN
void CMina::QueuePlayback(void* scheduler) {
    CAnim::QueuePlayback(scheduler);
    if (!Scheduler_GetEventSlot(ArmTimer)->IsSuspended())
        PauseEntry::Append(static_cast<CDynPtrArray*>(scheduler), PauseEntry::Timer, Scheduler_GetEventSlot(ArmTimer));
}
// !FUNC 0x0041b210 END

// !FUNC 0x0041bd90 BEGIN
void* CMina::CreateObject() {
    return new CMina;
}
// !FUNC 0x0041bd90 END

// !FUNC 0x0041c010 BEGIN
CMina::~CMina() {
    if (zone)
        zoneManager->ReleaseDangerZoneNode(zone);
}
// !FUNC 0x0041c010 END

// !FUNC 0x0041c0d0 BEGIN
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
// !FUNC 0x0041c0d0 END

// !FUNC 0x0041c530 BEGIN
// !FUNC 0x0041c530 END

// !FUNC 0x0041cb70 BEGIN
CMina::CMina(CBulanek* owner) {
    EnableEvents(CDSEventRecord::Notify);
    source = owner;
    zone = NULL;
    armed = false;
    zoneManager = owner->GetGaming();
    const uchar facing = static_cast<uchar>(owner->GetFacing());
    CDSImage::Point point(mineOffsets[facing].x, mineOffsets[facing].y);
    point.x += owner->GetBounds().left;
    point.y += owner->GetBounds().top;
    bounds.SetOrigin(point);
    CDSStreamReference<IDSVideoSource> sequence(
        dsApp->resources->GetResource(MineSequence, NULL), videoSourceInterface);
    BindSequence(sequence);
    SetTrack(0, IDSAnim::PlayOnShow, NULL);
    SetDepthOffset(MineDepth);
}
// !FUNC 0x0041cb70 END

// !FUNC 0x0041cce0 BEGIN
CMina::CMina(CGaming* gaming, int x, int y) {
    EnableEvents(CDSEventRecord::Notify);
    zoneManager = gaming;
    source = NULL;
    zone = NULL;
    armed = false;

    CDSObject* resource = dsApp->resources->GetResource(MineSequence, NULL);
    CDSStreamReference<IDSVideoSource> sequence(resource, videoSourceInterface);
    const IDSImage::Point& dimensions = sequence->dimensions;
    CDSImage::Point origin(x - dimensions.x / 2, y - dimensions.y - 2);
    bounds.SetOrigin(origin);
    BindSequence(sequence);
    SetTrack(0, IDSAnim::PlayOnShow, NULL);
    SetDepthOffset(MineDepth);
}
// !FUNC 0x0041cce0 END

// !FUNC 0x0041e070 BEGIN
bool CMina::ExplodeMine() {
    if (!armed)
        return false;
    armed = false;
    Hide();
    PostDetach();
    uchar ownerSlot = GameSlot::None;
    if (source)
        ownerSlot = source->GetSlot();
    zoneManager->CGaming_AddEntity(new CExplosion(&bounds, ownerSlot), GameLayer::ByDepth);
    return true;
}
// !FUNC 0x0041e070 END

// !FUNC 0x0041efb0 BEGIN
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
// !FUNC 0x0041efb0 END
