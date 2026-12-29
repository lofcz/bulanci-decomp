#include "CDSMpx.h"
#include "CDSMpxDecoder.h"
#include "CDSClassRegistry.h"
#include "CDSDirectSound.h"
#include "CDSEasyMemStream.h"
#include <limits.h>

// !FUNC 0x0047dc40 BEGIN
ClassRegEntry mpxClass(CDSMpx::ClassId, &objectClass, CDSMpx::CreateObject);
// !FUNC 0x0047dc40 END

// !FUNC 0x0047edf0 BEGIN
// !FUNC 0x0047edf0 END

// !FUNC 0x0047dc70 BEGIN
CDSInterfaceLink mpxAudioSource(&mpxClass, &audioSourceInterface,
    CastClassInterface<CDSMpx, IDSAudioSource>);
// !FUNC 0x0047dc70 END

// !FUNC 0x0047ee00 BEGIN
// !FUNC 0x0047ee00 END

// !FUNC 0x0047dca0 BEGIN
CDSInterfaceLink mpxReferenced(&mpxClass, &referencedInterface,
    CastClassInterface<CDSMpx, IDSReferenced>);
// !FUNC 0x0047dca0 END

// !FUNC 0x0047ee10 BEGIN
// !FUNC 0x0047ee10 END

// !FUNC 0x004465d0 BEGIN
// !FUNC 0x004465d0 END

// !FUNC 0x00432f10 BEGIN
ClassRegEntry* CDSMpx::GetObjectClassTable() {
    return &mpxClass;
}
// !FUNC 0x00432f10 END

// !FUNC 0x00432f20 BEGIN
// !FUNC 0x00432f20 END

// !FUNC 0x00432f30 BEGIN
// !FUNC 0x00432f30 END

// !FUNC 0x00432f40 BEGIN
CDSMpx::~CDSMpx() {}
// !FUNC 0x00432f40 END

// !FUNC 0x00432fc0 BEGIN
// !FUNC 0x00432fc0 END

// !FUNC 0x00446670 BEGIN
int CDSMpx::QuantizeSample(int sample) {
    const int sampleBits = sizeof(CDSMpxDecoder::PcmSample) * CHAR_BIT;
    const int shift = MAD_F_FRACBITS + 1 - sampleBits;
    sample += 1u << (shift - 1);
    if (sample >= MAD_F_ONE)
        sample = MAD_F_ONE - 1;
    else if (sample < -MAD_F_ONE)
        sample = -MAD_F_ONE;
    return sample >> shift;
}
// !FUNC 0x00446670 END

// !FUNC 0x004466a0 BEGIN
void CDSMpx::Close(void* handle) {
    delete static_cast<CDSMpxDecoder*>(handle);
}
// !FUNC 0x004466a0 END

// !FUNC 0x004469a0 BEGIN
void CDSMpx::Read(void** handle, void* buffer, uint size) {
    static_cast<CDSMpxDecoder*>(*handle)->ReadPCM(buffer, size);
}
// !FUNC 0x004469a0 END

// !FUNC 0x004469c0 BEGIN
void* __cdecl CDSMpx::CreateObject() {
    return new CDSMpx;
}
// !FUNC 0x004469c0 END

// !FUNC 0x00446b00 BEGIN
void* CDSMpx::Open() {
    source->Seek(dataOffset, IDSStream::SeekFromStart);
    return new CDSMpxDecoder(source, encodedBytes);
}
// !FUNC 0x00446b00 END

// !FUNC 0x00446b90 BEGIN
void CDSMpx::GetSourceInfo() {
    if (source->GetOwner()->GetObjectClassTable()->id == CDSEasyMemStream::ClassId)
        return;

    if (!currentSound->HasAudioDevice())
        return;

    source.Reset(source->CreateFromSlice(dataOffset, encodedBytes));
    dataOffset = 0;
}
// !FUNC 0x00446b90 END
