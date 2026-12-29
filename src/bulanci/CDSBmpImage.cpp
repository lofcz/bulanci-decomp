#include "CDSBmpImage.h"
#include "CDSAllocator.h"
#include "_Globals.h"

// !FUNC 0x0047cce0 BEGIN
/* 47CCE0-47CD02 00022 */
ClassRegEntry bmpImageClass(0x16, &DAT_004b7bfc, CDSBmpImage::CreateObject);
// !FUNC 0x0047cce0 END

// !FUNC 0x0047e860 BEGIN
/* 47E860-47E861 00001 */
// Compiler-generated exit callback for bmpImageClass.
// !FUNC 0x0047e860 END

// !FUNC 0x0047cd10 BEGIN
/* 47CD10-47CD35 00025 */
CDSInterfaceLink bmpImageInterface(&bmpImageClass, &DAT_004b8268,
    CastClassInterface<CDSBmpImage, IDSImage>);
// !FUNC 0x0047cd10 END

// !FUNC 0x0047e870 BEGIN
/* 47E870-47E871 00001 */
// Compiler-generated exit callback for bmpImageInterface.
// !FUNC 0x0047e870 END

// !FUNC 0x0047cd40 BEGIN
/* 47CD40-47CD65 00025 */
CDSInterfaceLink bmpImageReferenced(&bmpImageClass, &DAT_004b7c20,
    CastClassInterface<CDSBmpImage, IDSReferenced>);
// !FUNC 0x0047cd40 END

// !FUNC 0x0047e880 BEGIN
/* 47E880-47E881 00001 */
// Compiler-generated exit callback for bmpImageReferenced.
// !FUNC 0x0047e880 END

// !FUNC 0x004320b0 BEGIN
/* 4320B0-4320BF 0000F */
// CastClassInterface specialization for IDSReferenced.
// !FUNC 0x004320b0 END

// !FUNC 0x0047cd70 BEGIN
/* 47CD70-47CD95 00025 */
CDSInterfaceLink bmpImageStreamable(&bmpImageClass, &DAT_004b7cd8,
    CastClassInterface<CDSBmpImage, IDSStreamable>);
// !FUNC 0x0047cd70 END

// !FUNC 0x0047e890 BEGIN
/* 47E890-47E891 00001 */
// Compiler-generated exit callback for bmpImageStreamable.
// !FUNC 0x0047e890 END

// !FUNC 0x00435c10 BEGIN
/* 435C10-435C1F 0000F */
// CastClassInterface specialization for IDSStreamable.
// !FUNC 0x00435c10 END

// !FUNC 0x0047cda0 BEGIN
/* 47CDA0-47CDC5 00025 */
CDSInterfaceLink bmpImageResource(&bmpImageClass, &DAT_004b7f04,
    CastClassInterface<CDSBmpImage, IDSResource>);
// !FUNC 0x0047cda0 END

// !FUNC 0x0047e8a0 BEGIN
/* 47E8A0-47E8A1 00001 */
// Compiler-generated exit callback for bmpImageResource.
// !FUNC 0x0047e8a0 END

// !FUNC 0x00431430 BEGIN
/* 431430-43143F 0000F */
// CastClassInterface specialization for IDSResource.
// !FUNC 0x00431430 END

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
    return reinterpret_cast<char**>(&bmpImageClass);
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
void* __cdecl CDSBmpImage::CreateObject() {
    return new CDSBmpImage;
}
// !FUNC 0x004326e0 END

// !FUNC 0x00432700 BEGIN
// VC8 generates the primary deleting destructor.
// !FUNC 0x00432700 END
