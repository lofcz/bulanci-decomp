#include "CDSBmpImage.h"
#include "CDSAllocator.h"
#include "_Globals.h"

CDSObject* CDSBmpImage::GetOwner() {
    return reinterpret_cast<CDSObject*>(this);
}

void CDSBmpImage::ReleaseObject() {
    ReleaseRef();
}

// !FUNC 0x00425130 BEGIN
/* 425130-42515F 0002F */
void CDSBmpImage::RowScratch::Allocate(size_t size) {
    if (data)
        DAT_004b7c94.Free(data);
    data = 0;
    data = static_cast<uchar*>(DAT_004b7c94.Allocate(size));
}
// !FUNC 0x00425130 END

// !FUNC 0x00432230 BEGIN
/* 432230-432289 00059 */
CDSBmpImage::CDSBmpImage() {}
// !FUNC 0x00432230 END

// !FUNC 0x00432290 BEGIN
/* 432290-432296 00006 */
char** CDSBmpImage::GetObjectClassTable() {
    return reinterpret_cast<char**>(&DAT_004b7dc4);
}
// !FUNC 0x00432290 END

// !FUNC 0x004322a0 BEGIN
// VC8 generates the IDSReferenced deleting destructor adjustment.
// !FUNC 0x004322a0 END

// !FUNC 0x004322b0 BEGIN
// VC8 generates the IDSStreamable deleting destructor adjustment.
// !FUNC 0x004322b0 END

// !FUNC 0x004322c0 BEGIN
// VC8 generates the IDSResource deleting destructor adjustment.
// !FUNC 0x004322c0 END

// !FUNC 0x004322e0 BEGIN
// VC8 generates the IDSImage deleting destructor adjustment.
// !FUNC 0x004322e0 END

// !FUNC 0x00432330 BEGIN
/* 432330-4323C5 00095 */
CDSBmpImage::CDSBmpImage(const IDSImage::Point& size, int type, char packed)
    : IDSImage(size, type, packed) {
}
// !FUNC 0x00432330 END

// !FUNC 0x004323d0 BEGIN
// The implicit destructor detaches the resource and destroys the image.
// !FUNC 0x004323d0 END

// !FUNC 0x004326e0 BEGIN
/* 4326E0-4326F8 00018 */
CDSBmpImage* CDSBmpImage::CreateObject() {
    return new CDSBmpImage;
}
// !FUNC 0x004326e0 END

// !FUNC 0x00432700 BEGIN
// VC8 generates the primary deleting destructor.
// !FUNC 0x00432700 END
