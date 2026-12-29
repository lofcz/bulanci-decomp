#include "CDSAudioBank.h"
#include "CDSObject.h"


// !FUNC 0x00429240 BEGIN
/* 429240-429276 00036 */
void CDSAudioBank::ReleaseSampleSlots() {
    uint i = samples.count;
    while (i) {
        CDSObject::VirtualBase* sample = static_cast<CDSObject::VirtualBase*>(samples.entries[--i]);
        if (sample)
            sample->ReleaseObject();
    }
    samples.CDSPtrSlotVec_Resize(0);
}
// !FUNC 0x00429240 END

// !FUNC 0x004292f0 BEGIN
/* 4292F0-4292F6 00006 */
char** CDSAudioBank::GetObjectClassTable() {
    return reinterpret_cast<char**>(&DAT_004b3ae0);
}
// !FUNC 0x004292f0 END

// !FUNC 0x00429310 BEGIN
// Generated from the virtual destructor.
// !FUNC 0x00429310 END

// !FUNC 0x00429320 BEGIN
// Generated from the virtual destructor.
// !FUNC 0x00429320 END

// !FUNC 0x00429330 BEGIN
// Generated from the virtual destructor.
// !FUNC 0x00429330 END

// !FUNC 0x004293e0 BEGIN
/* 4293E0-429468 00088 */
CDSAudioBank::~CDSAudioBank() {
    ReleaseSampleSlots();
}
// !FUNC 0x004293e0 END

// !FUNC 0x0042985a BEGIN
/* 42985A-429874 0001A */
uchar CDSAudioBank::Catch_0042985a() { STUB_BODY(); return 0; }
// !FUNC 0x0042985a END

// !FUNC 0x00429470 BEGIN
/* 429470-4294AF 0003F */
CDSAudioBank* CDSAudioBank::Create() {
    return new CDSAudioBank;
}
// !FUNC 0x00429470 END

// !FUNC 0x004294b0 BEGIN
// Generated from the virtual destructor.
// !FUNC 0x004294b0 END

