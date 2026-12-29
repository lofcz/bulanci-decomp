#include "CDeath.h"
#include "CGame.h"
#include "CDSApp.h"
#include "SequenceRef.h"
#include "CBulanek.h"
#include "CGaming.h"
#include "CDSClassRegistry.h"

// Rows select player tracks and columns select the incoming direction.
uint DAT_004aefb8[16] = {
    0x10129, 0x1012a, 0, 0,
    0x1012b, 0x1012c, 0, 0,
    0, 0, 0x1012e, 0x1012d,
    0, 0, 0x10128, 0x10127
};
uint DAT_004aeff8[4] = { 0x100ce, 0x100d0, 0x100d2, 0x100cc };
uint DAT_004af008[4] = { 0x100cf, 0x100d1, 0x100d3, 0x100cd };

// !FUNC 0x0047bcf0 BEGIN
/* 47BCF0-47BD15 00025 */
// src: reasoned from the class ID and factory registered at 47BCF0.
ClassRegEntry deathClass(0x7f3, &DAT_004b3768, CDeath::CreateObject);
// !FUNC 0x0047bcf0 END

// !FUNC 0x0047e290 BEGIN
/* 47E290-47E291 00001 */
// Compiler-generated cleanup for deathClass.
// !FUNC 0x0047e290 END

// !FUNC 0x00417a40 BEGIN
/* 417A40-417A6F 0002F */
// src: reasoned from the collision cutoff set by BindAnimation at 41C70A and 41C725.
void CDeath::OnDirty(CDSImage::Raster* image, const RECT* areas, uint count) {
    IDSBitmap::OnDirty(image, areas, count);
    if (active && player.CurrentFrame() >= deactivationFrame)
        active = 0;
}
// !FUNC 0x00417a40 END

// !FUNC 0x00417a70 BEGIN
/* 417A70-417A83 00013 */
// src: RTTI CDeath, ODSImage vtable 482110.
void CDeath::OnRegions(CDSImage::Raster*, int, const CDSImage::Region* regions) {
    origin = regions->position;
}
// !FUNC 0x00417a70 END

// !FUNC 0x00417a90 BEGIN
/* 417A90-417AE5 00055 */
// src: RTTI CDeath, ODSImage vtable 482110.
void CDeath::OnFrameTime(CDSImage::Raster*, ushort) {
    if (gaming->MissingFlags(Modal))
        return;
    Hide();
    if (actor->IsLocalPlayer() && !actor->HasReachedDeathLimit())
        gaming->PostEvent(0x200, 0xf6, reinterpret_cast<uint>(actor), 0);
}
// !FUNC 0x00417a90 END

// !FUNC 0x00419a80 BEGIN
/* 419A80-419A86 00006 */
// src: RTTI CDeath, vtable 482184.
ClassRegEntry* CDeath::GetObjectClassTable() {
    return &deathClass;
}
// !FUNC 0x00419a80 END

// !FUNC 0x0041a860 BEGIN
/* 41A860-41A8B3 00053 */
// src: RTTI CDeath, factory 41BC40.
CDeath::CDeath() {}
// !FUNC 0x0041a860 END

// !FUNC 0x00419a00 BEGIN
/* 419A00-419A79 00079 */
// src: reasoned from the actor and arena passed at 41FA4C.
CDeath::CDeath(CBulanek* owner, CGaming*, uint flags) {
    actor = owner;
    direction = flags & 3;
    alternate = (flags & 0x80) != 0;
}
// !FUNC 0x00419a00 END

// !FUNC 0x0041bc40 BEGIN
/* 41BC40-41BCA7 00067 */
// src: RTTI CDeath, allocation size 108h.
void* __cdecl CDeath::CreateObject() {
    return new CDeath;
}
// !FUNC 0x0041bc40 END

// !FUNC 0x0041b1c0 BEGIN
/* 41B1C0-41B1C5 00005 */
// src: RTTI CDeath and CDeath2, slots 4821FC and 482304 share this tail call.
void CDeath::QueuePlayback(void* entries) {
    CAnim::QueuePlayback(entries);
}
// !FUNC 0x0041b1c0 END

// !FUNC 0x0041c610 BEGIN
/* 41C610-41C857 00247 */
// src: reasoned from the directional animation tables used by 41C610.
void CDeath::BindAnimation() {
    uint resource;
    uint facing;
    if (alternate) {
        resource = DAT_004aeff8[direction];
        facing = direction;
        if (actor->IsVampireSlot())
            resource = DAT_004af008[direction];
    } else {
        uint index = direction + actor->player.CurrentTrack() * 4;
        if (direction < 2) {
            while (!DAT_004aefb8[index])
                index -= 4;
        } else {
            while (!DAT_004aefb8[index])
                index += 4;
        }
        facing = index / 4;
        resource = DAT_004aefb8[index];
    }
    actor->SetFacingTrack(facing, false);
    SequenceRef sequence(static_cast<CDSApp*>(DAT_004b3b88)->resources->GetResource(resource, NULL));
    if (alternate)
        deactivationFrame = 3;
    else
        deactivationFrame = static_cast<int>(sequence.source->frameCount) * 3 / 4;
    BindSequence(sequence.source);
    SetTrack(0, 1, NULL);
    CGame::BuildTeamPaletteLut(static_cast<uint*>(image->GetPaletteBuffer()), actor->GetColor());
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
// !FUNC 0x0041c610 END
