#include "CDSMpx.h"
#include "CDSMpxDecoder.h"
#include "CDSClassRegistry.h"
#include "CDSDirectSound.h"
#include "CDSEasyMemStream.h"
#include <limits.h>

ClassRegEntry mpxClass(CDSMpx::ClassId, &objectClass, CDSMpx::CreateObject);

CDSInterfaceLink mpxAudioSource(&mpxClass, &audioSourceInterface,
    CastClassInterface<CDSMpx, IDSAudioSource>);

CDSInterfaceLink mpxReferenced(&mpxClass, &referencedInterface,
    CastClassInterface<CDSMpx, IDSReferenced>);

ClassRegEntry* CDSMpx::GetObjectClassTable() {
    return &mpxClass;
}

CDSMpx::~CDSMpx() {}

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

void CDSMpx::Close(Handle handle) {
    delete reinterpret_cast<CDSMpxDecoder*>(handle);
}

void CDSMpx::Read(Handle& handle, void* buffer, uint size) {
    reinterpret_cast<CDSMpxDecoder*>(handle)->ReadPCM(buffer, size);
}

void* __cdecl CDSMpx::CreateObject() {
    return new CDSMpx;
}

IDSAudioSource::Handle CDSMpx::Open() {
    source->Seek(dataOffset, IDSStream::SeekFromStart);
    return reinterpret_cast<Handle>(new CDSMpxDecoder(source, encodedBytes));
}

void CDSMpx::Preload() {
    if (source->GetOwner()->GetObjectClassTable()->id == CDSEasyMemStream::ClassId)
        return;

    if (!directSound->HasAudioDevice())
        return;

    source.Reset(source->CreateFromSlice(dataOffset, encodedBytes));
    dataOffset = 0;
}
