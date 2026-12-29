#include "CDeath2.h"
#include "CBulanek.h"
#include "CGame.h"
#include "CDSApp.h"
#include "SequenceRef.h"
#include "CGaming.h"
#include "CDSClassRegistry.h"

// !FUNC 0x0047bd20 BEGIN
/* 47BD20-47BD45 00025 */
// src: reasoned from the class ID and factory registered at 47BD20.
ClassRegEntry death2Class(0x81e, &DAT_004b3768, CDeath2::CreateObject);
// !FUNC 0x0047bd20 END

// !FUNC 0x0047e2a0 BEGIN
/* 47E2A0-47E2A1 00001 */
// Compiler-generated cleanup for death2Class.
// !FUNC 0x0047e2a0 END

// !FUNC 0x00417af0 BEGIN
/* 417AF0-417B03 00013 */
// src: RTTI CDeath2, ODSImage vtable 482218.
void CDeath2::OnRegions(CDSImage::Raster*, int, const CDSImage::Region* regions) {
    origin = regions->position;
}
// !FUNC 0x00417af0 END

// !FUNC 0x00417b10 BEGIN
/* 417B10-417B2E 0001E */
// src: RTTI CDeath2, ODSImage vtable 482218.
void CDeath2::OnFrameTime(CDSImage::Raster*, ushort) {
    if (gaming->MissingFlags(Modal))
        return;
    Hide();
}
// !FUNC 0x00417b10 END

// !FUNC 0x00419b00 BEGIN
/* 419B00-419B06 00006 */
// src: RTTI CDeath2, vtable 48228C.
ClassRegEntry* CDeath2::GetObjectClassTable() {
    return &death2Class;
}
// !FUNC 0x00419b00 END

// !FUNC 0x0041a8c0 BEGIN
/* 41A8C0-41A913 00053 */
// src: RTTI CDeath2, factory 41BCB0.
CDeath2::CDeath2() {}
// !FUNC 0x0041a8c0 END

// !FUNC 0x00419aa0 BEGIN
/* 419AA0-419AFF 0005F */
// src: reasoned from the actor and arena passed at 41FAAB.
CDeath2::CDeath2(CBulanek* owner, CGaming*) {
    actor = owner;
}
// !FUNC 0x00419aa0 END

// !FUNC 0x0041bcb0 BEGIN
/* 41BCB0-41BD17 00067 */
// src: RTTI CDeath2, allocation size FCh.
void* __cdecl CDeath2::CreateObject() {
    return new CDeath2;
}
// !FUNC 0x0041bcb0 END

// src: RTTI CDeath2, slot 482304 shares 41B1C0 with CDeath.
void CDeath2::QueuePlayback(void* entries) {
    CAnim::QueuePlayback(entries);
}

// !FUNC 0x0041c860 BEGIN
/* 41C860-41C993 00133 */
// src: reasoned from the rising ghost in sequence 100DA and the animation anchor at 4166D0.
void CDeath2::BindAnimation() {
    SequenceRef sequence(static_cast<CDSApp*>(DAT_004b3b88)->resources->GetResource(0x100da, NULL));
    BindSequence(sequence.source);
    SetTrack(0, 1, NULL);
    CGame::BuildTeamPaletteLut(static_cast<uint*>(image->GetPaletteBuffer()), actor->GetColor());
    CDSImage::Point anchor;
    actor->GetAnimationAnchor(&anchor);
    bounds.MoveTo(CDSImage::Point(anchor.x - origin.x, anchor.y - origin.y));
    SetDepthOffset(actor->GetSpatialBucketKey() - bounds.bottom);
}
// !FUNC 0x0041c860 END

