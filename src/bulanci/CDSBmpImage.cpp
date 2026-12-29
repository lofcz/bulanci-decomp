#include "CDSBmpImage.h"
#include "_Globals.h"

// !FUNC 0x00425130 BEGIN
/* 425130-42515F 0002F */
void CDSBmpImage::RowScratch::Allocate(size_t size) {
    _Globals* allocator = reinterpret_cast<_Globals*>(&DAT_004b7c94);
    if (data)
        allocator->Runtime_Free(data);
    data = 0;
    data = static_cast<uchar*>(allocator->Runtime_MallocOrThrow(size));
}
// !FUNC 0x00425130 END


// !FUNC 0x00432290 BEGIN
/* 432290-432296 00006 */
uchar* CDSBmpImage::CDSBmpImage_GetClassData() {
    return reinterpret_cast<uchar*>(&DAT_004b7dc4);
}
// !FUNC 0x00432290 END

// !FUNC 0x004322a0 BEGIN
/* 4322A0-4322A8 00008 */
uchar CDSBmpImage::CDSBmpImage_scalar_deleting_dtor_thunk_n0x4c(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x004322a0 END

// !FUNC 0x004322b0 BEGIN
/* 4322B0-4322B8 00008 */
uchar CDSBmpImage::CDSBmpImage_scalar_deleting_dtor_thunk_n0x54(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x004322b0 END

// !FUNC 0x004322c0 BEGIN
/* 4322C0-4322C8 00008 */
uchar CDSBmpImage::CDSBmpImage_scalar_deleting_dtor_thunk_n0x58(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x004322c0 END

// !FUNC 0x004322e0 BEGIN
/* 4322E0-4322E8 00008 */
uchar CDSBmpImage::CDSBmpImage_scalar_deleting_dtor_thunk_n0x4(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x004322e0 END

// !FUNC 0x00432330 BEGIN
/* 432330-4323C5 00095 */
void* CDSBmpImage::CDSBmpImage_ctor(int* param_1, int param_2, char param_3) { STUB_BODY(); return 0; }
// !FUNC 0x00432330 END


// !FUNC 0x00432700 BEGIN
/* 432700-43271E 0001E */
// Q14: Explicit scalar deleting destructor.
CDSBmpImage* CDSBmpImage::Destroy(uint flags) {
    this->~CDSBmpImage();
    if (flags & 1)
        ::operator delete(this);
    return this;
}
// !FUNC 0x00432700 END



