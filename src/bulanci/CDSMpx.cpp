#include "CDSMpx.h"
#include "CDSMpxDecoder.h"
#include "CDSClassRegistry.h"
#include "CDSDirectSound.h"
#include "CDSEasyMemStream.h"
#include <limits.h>

ClassRegEntry CDSMpx::classInfo(ClassId, &CDSObject::classInfo, CreateObject);

CDSInterfaceLink CDSMpx::audioSourceLink(&classInfo, &IDSAudioSource::interfaceInfo,
    CastClassInterface<CDSMpx, IDSAudioSource>);

CDSInterfaceLink CDSMpx::referencedLink(&classInfo, &IDSReferenced::interfaceInfo,
    CastClassInterface<CDSMpx, IDSReferenced>);

ClassRegEntry* CDSMpx::GetObjectClassTable() {
    return &classInfo;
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
