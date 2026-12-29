#include "CDeath2.h"
#include "GameResource.h"
#include "CBulanek.h"
#include "CGame.h"
#include "CDSApp.h"
#include "IDSVideoSource.h"
#include "CGaming.h"
#include "CDSClassRegistry.h"

ClassRegEntry CDeath2::classInfo(ClassId, &CAnim::classInfo, CreateObject);

void CDeath2::OnRegions(CDSImage::Raster*, int, const CDSImage::Region* regions) {
    origin = regions->position;
}

void CDeath2::OnFrameMarker(CDSImage::Raster*, ushort) {
    if (gaming->MissingFlags(Modal))
        return;
    Hide();
}

ClassRegEntry* CDeath2::GetObjectClassTable() {
    return &classInfo;
}

CDeath2::CDeath2() {}

CDeath2::CDeath2(CBulanek* owner, CGaming*) {
    actor = owner;
}

void* __cdecl CDeath2::CreateObject() {
    return new CDeath2;
}

void CDeath2::QueuePlayback(CDynPtrArray* entries) {
    CAnim::QueuePlayback(entries);
}

void CDeath2::BindAnimation() {
    CDSReference<IDSVideoSource> sequence(
        dsApp->resources->GetResource(GameResource::GhostSequence, NULL), IDSVideoSource::interfaceInfo);
    BindSequence(sequence);
    SetTrack(0, IDSAnim::PlayOnShow, NULL);
    CGame::BuildPlayerPalette(GetImage()->GetPaletteEntries(), actor->GetColor());
    CDSImage::Point anchor;
    actor->GetAnimationAnchor(&anchor);
    bounds.MoveTo(CDSImage::Point(anchor.x - origin.x, anchor.y - origin.y));
    SetDepthOffset(actor->GetSpatialBucketKey() - bounds.bottom);
}
