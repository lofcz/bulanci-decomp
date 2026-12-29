#include "CDeath2.h"
#include "CBulanek.h"
#include "CGame.h"
#include "CDSApp.h"
#include "CDSFlxFile.h"
#include "CGaming.h"
#include "CDSClassRegistry.h"

ClassRegEntry death2Class(CDeath2::ClassId, &animClass, CDeath2::CreateObject);

void CDeath2::OnRegions(CDSImage::Raster*, int, const CDSImage::Region* regions) {
    origin = regions->position;
}

void CDeath2::OnFrameTime(CDSImage::Raster*, ushort) {
    if (gaming->MissingFlags(Modal))
        return;
    Hide();
}

ClassRegEntry* CDeath2::GetObjectClassTable() {
    return &death2Class;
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
    enum { GhostSequence = 0x100da };
    CDSStreamReference<IDSVideoSource> sequence(
        dsApp->resources->GetResource(GhostSequence, NULL), videoSourceInterface);
    BindSequence(sequence);
    SetTrack(0, IDSAnim::PlayOnShow, NULL);
    CGame::BuildTeamPaletteLut(static_cast<uint*>(GetImage()->GetPaletteBuffer()), actor->GetColor());
    CDSImage::Point anchor;
    actor->GetAnimationAnchor(&anchor);
    bounds.MoveTo(CDSImage::Point(anchor.x - origin.x, anchor.y - origin.y));
    SetDepthOffset(actor->GetSpatialBucketKey() - bounds.bottom);
}
