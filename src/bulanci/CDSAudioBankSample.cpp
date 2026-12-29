#include "CDSAudioBankSample.h"
#include "CDSClassRegistry.h"
#include "CDSDirectSound.h"
#include <string.h>

ClassRegEntry CDSAudioBankSample::classInfo(ClassId, &CDSObject::classInfo, CreateObject);

CDSInterfaceLink audioBankSampleSource(&CDSAudioBankSample::classInfo, &IDSAudioSource::interfaceInfo,
    CastClassInterface<CDSAudioBankSample, IDSAudioSource>);

CDSInterfaceLink audioBankSampleReferenced(&CDSAudioBankSample::classInfo, &IDSReferenced::interfaceInfo,
    CastClassInterface<CDSAudioBankSample, IDSReferenced>);

void CDSAudioBankSample::Read(Handle& offset, void* output, uint size) {
    if (!output)
        return;
    uchar* destination = static_cast<uchar*>(output);
    while (size) {
        uint chunkBytes = format.byteLength - offset;
        if (chunkBytes > size)
            chunkBytes = size;
        if (chunkBytes) {
            memcpy(destination, &pcmData[offset], chunkBytes);
            destination += chunkBytes;
            offset += chunkBytes;
            size -= chunkBytes;
        }
        if (offset >= format.byteLength)
            offset = 0;
    }
}

ClassRegEntry* CDSAudioBankSample::GetObjectClassTable() {
    return &classInfo;
}

void* CDSAudioBankSample::CreateObject() {
    return new CDSAudioBankSample;
}

CDSAudioBankSample::CDSAudioBankSample(IDSAudioSource* source, Handle& cursor, uint bytes) {
    format = source->format;
    format.byteLength = bytes;
    if (directSound->HasAudioDevice())
        pcmData.allocate(bytes);
    source->Read(cursor, pcmData.get(), bytes);
}
