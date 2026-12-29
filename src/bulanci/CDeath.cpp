#include "CDeath.h"
#include "GameEvent.h"
#include "CGame.h"
#include "CDSApp.h"
#include "CDSFlxFile.h"
#include "CBulanek.h"
#include "CGaming.h"
#include "CDSClassRegistry.h"

uint directionalDeathTracks[GameDirection::Count * GameDirection::Count] = {
    0x10129, 0x1012a, 0, 0,
    0x1012b, 0x1012c, 0, 0,
    0, 0, 0x1012e, 0x1012d,
    0, 0, 0x10128, 0x10127
};
uint blastDeathTracks[GameDirection::Count] = { 0x100ce, 0x100d0, 0x100d2, 0x100cc };
uint vampireDeathTracks[GameDirection::Count] = { 0x100cf, 0x100d1, 0x100d3, 0x100cd };

ClassRegEntry deathClass(CDeath::ClassId, &animClass, CDeath::CreateObject);

void CDeath::OnDirty(CDSImage::Raster* image, const RECT* areas, uint count) {
    IDSBitmap::OnDirty(image, areas, count);
    if (active && player.CurrentFrame() >= collisionEndFrame)
        active = false;
}

void CDeath::OnRegions(CDSImage::Raster*, int, const CDSImage::Region* regions) {
    origin = regions->position;
}

void CDeath::OnFrameTime(CDSImage::Raster*, ushort) {
    if (gaming->MissingFlags(Modal))
        return;
    Hide();
    if (actor->IsLocalPlayer() && !actor->HasReachedDeathLimit())
        gaming->PostEvent(CDSEventRecord::Notify, GameEvent::Respawn, reinterpret_cast<uint>(actor), 0);
}

ClassRegEntry* CDeath::GetObjectClassTable() {
    return &deathClass;
}

CDeath::CDeath() {}

CDeath::CDeath(CBulanek* owner, CGaming*, uint flags) {
    actor = owner;
    hitDirection = flags & DirectionMask;
    blastDeath = (flags & Blast) != 0;
}

void* __cdecl CDeath::CreateObject() {
    return new CDeath;
}

void CDeath::QueuePlayback(CDynPtrArray* entries) {
    CAnim::QueuePlayback(entries);
}

void CDeath::BindAnimation() {
    enum { BlastCollisionFrames = 3 };
    uint resourceId;
    uint facing;
    if (blastDeath) {
        resourceId = blastDeathTracks[hitDirection];
        facing = hitDirection;
        if (actor->IsVampireSlot())
            resourceId = vampireDeathTracks[hitDirection];
    } else {
        uint index = hitDirection + actor->GetFacing() * GameDirection::Count;
        if (hitDirection < GameDirection::Up) {
            while (!directionalDeathTracks[index])
                index -= GameDirection::Count;
        } else {
            while (!directionalDeathTracks[index])
                index += GameDirection::Count;
        }
        facing = index / GameDirection::Count;
        resourceId = directionalDeathTracks[index];
    }
    actor->SetFacingTrack(facing, false);
    CDSStreamReference<IDSVideoSource> sequence(
        dsApp->resources->GetResource(resourceId, NULL), videoSourceInterface);
    if (blastDeath)
        collisionEndFrame = BlastCollisionFrames;
    else
        collisionEndFrame = static_cast<int>(sequence->frameCount) * 3 / 4;
    BindSequence(sequence);
    SetTrack(0, IDSAnim::PlayOnShow, NULL);
    CGame::BuildTeamPaletteLut(static_cast<uint*>(GetImage()->GetPaletteBuffer()), actor->GetColor());
    CDSImage::Point anchor;
    actor->GetAnimationAnchor(&anchor);
    bounds.MoveTo(CDSImage::Point(anchor.x - origin.x, anchor.y - origin.y));
    SetDepthOffset(actor->GetSpatialBucketKey() - bounds.bottom);
    CDSRect area(0, 0, 0, 0);
    actor->GetWorldCollisionRect(&area);
    area.Offset(-bounds.left, -bounds.top);
    collision = area;
    active = true;
}
