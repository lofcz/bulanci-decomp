#include "CDeath.h"
#include "GameResource.h"
#include "GameEvent.h"
#include "CGame.h"
#include "CDSApp.h"
#include "IDSVideoSource.h"
#include "CBulanek.h"
#include "CGaming.h"
#include "CDSClassRegistry.h"

static uint directionalDeathTracks[GameDirection::Count * GameDirection::Count] = {
    GameResource::DeathLeftLeft, GameResource::DeathLeftRight, 0, 0,
    GameResource::DeathRightLeft, GameResource::DeathRightRight, 0, 0,
    0, 0, GameResource::DeathUpUp, GameResource::DeathUpDown,
    0, 0, GameResource::DeathDownUp, GameResource::DeathDownDown
};
static uint blastDeathTracks[GameDirection::Count] = {
    GameResource::BlastLeft, GameResource::BlastRight, GameResource::BlastUp, GameResource::BlastDown
};
static uint vampireDeathTracks[GameDirection::Count] = {
    GameResource::VampireBlastLeft, GameResource::VampireBlastRight, GameResource::VampireBlastUp, GameResource::VampireBlastDown
};

ClassRegEntry CDeath::classInfo(ClassId, &CAnim::classInfo, CreateObject);

void CDeath::OnDirty(CDSImage::Raster* image, const RECT* areas, uint count) {
    IDSBitmap::OnDirty(image, areas, count);
    if (active && player.CurrentFrame() >= collisionEndFrame)
        active = false;
}

void CDeath::OnRegions(CDSImage::Raster*, int, const CDSImage::Region* regions) {
    frameAnchor = regions->position;
}

void CDeath::OnFrameMarker(CDSImage::Raster*, ushort) {
    if (gaming->MissingFlags(Modal))
        return;
    Hide();
    if (actor->IsLocalPlayer() && !actor->HasReachedDeathLimit())
        gaming->PostEvent(CDSEventRecord::Notify, GameEvent::Respawn, GameEvent::RespawnData(actor), 0);
}

ClassRegEntry* CDeath::GetObjectClassTable() {
    return &classInfo;
}

CDeath::CDeath() {}

CDeath::CDeath(CBulanek* owner, CGaming*, uint flags) {
    actor = owner;
    hitDirection = flags & GameDirection::Mask;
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
    CDSReference<IDSVideoSource> sequence(
        dsApp->resources->GetResource(resourceId, NULL), IDSVideoSource::interfaceInfo);
    if (blastDeath)
        collisionEndFrame = BlastCollisionFrames;
    else
        collisionEndFrame = static_cast<int>(sequence->format.frameCount) * 3 / 4;
    BindSequence(sequence);
    SetTrack(0, IDSAnim::PlayOnShow, NULL);
    CGame::BuildPlayerPalette(GetImage()->GetPaletteEntries(), actor->GetColor());
    CDSImage::Point actorAnchor;
    actor->GetAnimationAnchor(&actorAnchor);
    bounds.MoveTo(CDSImage::Point(actorAnchor.x - frameAnchor.x, actorAnchor.y - frameAnchor.y));
    SetDepthOffset(actor->GetDrawDepth() - bounds.bottom);
    CDSRect area(0, 0, 0, 0);
    actor->GetWorldCollisionRect(&area);
    area.Offset(-bounds.left, -bounds.top);
    collision = area;
    active = true;
}
