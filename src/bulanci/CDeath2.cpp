#include "CDeath2.h"
#include "CGaming.h"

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
void CDeath2::OnFrameTime(CDSImage::Raster*, uint) {
    if (gaming->MissingFlags(Modal))
        return;
    Hide();
}
// !FUNC 0x00417b10 END

// !FUNC 0x00419b00 BEGIN
/* 419B00-419B06 00006 */
// src: RTTI CDeath2, vtable 48228C.
char** CDeath2::GetObjectClassTable() {
    return reinterpret_cast<char**>(&DAT_004b37f0);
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
CDeath2* CDeath2::CreateObject() {
    return new CDeath2;
}
// !FUNC 0x0041bcb0 END

// !FUNC 0x0041c860 BEGIN
/* 41C860-41C993 00133 */
void CDeath2::BindAnimation() { STUB_BODY(); }
// !FUNC 0x0041c860 END

