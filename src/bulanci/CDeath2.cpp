#include "CDeath2.h"
#include <stddef.h>

// !FUNC 0x00417af0 BEGIN
/* 417AF0-417B03 00013 */
void CDeath2::AnimationListener::UpdateStateFromParams(uint, uint, const int* params) {
    CDeath2* owner = reinterpret_cast<CDeath2*>(reinterpret_cast<uchar*>(this) - offsetof(CDeath2, animation));
    owner->state[0] = params[1];
    owner->state[1] = params[2];
}
// !FUNC 0x00417af0 END

// !FUNC 0x00417b10 BEGIN
/* 417B10-417B2E 0001E */
void CDeath2::CDeath2_HideViewIfParentShown(CDSUpdatedItem* param_1) { STUB_BODY(); }
// !FUNC 0x00417b10 END

// !FUNC 0x00419b00 BEGIN
/* 419B00-419B06 00006 */
uchar* CDeath2::CDeath2_GetClassTable() {
    return reinterpret_cast<uchar*>(&DAT_004b37f0);
}
// !FUNC 0x00419b00 END

// !FUNC 0x0041a8c0 BEGIN
/* 41A8C0-41A913 00053 */
void* CDeath2::CDeath2_SubobjectCtor() { STUB_BODY(); return 0; }
// !FUNC 0x0041a8c0 END

// !FUNC 0x00419aa0 BEGIN
/* 419AA0-419AFF 0005F */
void* CDeath2::CDeath2_ctor(CBulanek* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00419aa0 END

