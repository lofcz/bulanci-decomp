#include "CDeath2.h"
#include "CBulanek.h"
#include "CGame.h"
#include "CDSApp.h"
#include "CDSFlxFile.h"
#include "CGaming.h"
#include "CDSClassRegistry.h"

// !FUNC 0x0047bd20 BEGIN
ClassRegEntry death2Class(CDeath2::ClassId, &animClass, CDeath2::CreateObject);
// !FUNC 0x0047bd20 END

// !FUNC 0x0047e2a0 BEGIN
// !FUNC 0x0047e2a0 END

// !FUNC 0x00417af0 BEGIN
void CDeath2::OnRegions(CDSImage::Raster*, int, const CDSImage::Region* regions) {
    origin = regions->position;
}
// !FUNC 0x00417af0 END

// !FUNC 0x00417b10 BEGIN
void CDeath2::OnFrameTime(CDSImage::Raster*, ushort) {
    if (gaming->MissingFlags(Modal))
        return;
    Hide();
}
// !FUNC 0x00417b10 END

// !FUNC 0x00419b00 BEGIN
ClassRegEntry* CDeath2::GetObjectClassTable() {
    return &death2Class;
}
// !FUNC 0x00419b00 END

// !FUNC 0x0041a8c0 BEGIN
CDeath2::CDeath2() {}
// !FUNC 0x0041a8c0 END

// !FUNC 0x00419aa0 BEGIN
CDeath2::CDeath2(CBulanek* owner, CGaming*) {
    actor = owner;
}
// !FUNC 0x00419aa0 END

// !FUNC 0x0041bcb0 BEGIN
void* __cdecl CDeath2::CreateObject() {
    return new CDeath2;
}
// !FUNC 0x0041bcb0 END

void CDeath2::QueuePlayback(void* entries) {
    CAnim::QueuePlayback(entries);
}

// !FUNC 0x0041c860 BEGIN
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
// !FUNC 0x0041c860 END
