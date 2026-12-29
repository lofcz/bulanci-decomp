#include "CDSAudioBank.h"
#include "CDSObject.h"
#include "_Globals.h"


// !FUNC 0x00429240 BEGIN
/* 429240-429276 00036 */
void CDSAudioBank::CDSAudioBank_ReleaseSampleSlots() {
    uint i = samples.count;
    while (i) {
        CDSObject* sample = static_cast<CDSObject*>(samples.entries[--i]);
        if (sample)
            sample->objectVtable->release(sample);
    }
    samples.CDSPtrSlotVec_Resize(0);
}
// !FUNC 0x00429240 END

// !FUNC 0x004292f0 BEGIN
/* 4292F0-4292F6 00006 */
uchar* CDSAudioBank::CDSAudioBank_GetTypeInfo() {
    return reinterpret_cast<uchar*>(&DAT_004b3ae0);
}
// !FUNC 0x004292f0 END

// !FUNC 0x00429310 BEGIN
/* 429310-429318 00008 */
uchar CDSAudioBank::CDSAudioBank_ScalarDeletingDtor_thunk_Sub0c(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00429310 END

// !FUNC 0x00429320 BEGIN
/* 429320-429328 00008 */
uchar CDSAudioBank::CDSAudioBank_AdjustOffsetDtor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00429320 END

// !FUNC 0x00429330 BEGIN
/* 429330-429338 00008 */
uchar CDSAudioBank::CDSAudioBank_ScalarDeletingDtor_thunk(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00429330 END

// !FUNC 0x004293e0 BEGIN
/* 4293E0-429468 00088 */
uchar CDSAudioBank::CDSAudioBank_dtor(uint* param_1, uint param_2) { STUB_BODY(); return 0; }
// !FUNC 0x004293e0 END

// !FUNC 0x004294b0 BEGIN
/* 4294B0-4294CE 0001E */
void* CDSAudioBank::CDSAudioBank_ScalarDeletingDtor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x004294b0 END



// !FUNC 0x0042985a BEGIN
/* 42985A-429874 0001A */
uchar CDSAudioBank::Catch_0042985a() { STUB_BODY(); return 0; }
// !FUNC 0x0042985a END

// !FUNC 0x00429470 BEGIN
/* 429470-4294AF 0003F */
CDSAudioBank* CDSAudioBank::Create() {
    extern unsigned char DAT_00486eec, DAT_00486ed8, DAT_00486ec0, DAT_00486ea4;
    CDSAudioBank* bank = static_cast<CDSAudioBank*>(_Globals::OperatorNewWithBadAlloc(sizeof(CDSAudioBank)));
    if (bank) {
        bank->refs = 1;
        bank->state = 0;
        bank->primary = &DAT_00486eec;
        bank->referencedInterface = &DAT_00486ed8;
        bank->resourceInterface = &DAT_00486ec0;
        bank->streamableInterface = &DAT_00486ea4;
        bank->samples.entries = 0;
        bank->samples.count = 0;
        return bank;
    }
    return 0;
}
// !FUNC 0x00429470 END

