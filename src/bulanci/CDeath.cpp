#include "CDeath.h"
#include "CBulanek.h"
#include "CGaming.h"
#include "CDSClassRegistry.h"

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
void CDeath::OnFrameTime(CDSImage::Raster*, uint) {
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
void CDeath::BindAnimation() { STUB_BODY(); }
// !FUNC 0x0041c610 END

