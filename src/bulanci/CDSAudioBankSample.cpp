#include "CDSAudioBankSample.h"
#include "CDSClassRegistry.h"
#include "CDSDirectSound.h"
#include <string.h>

ClassRegEntry audioBankSampleClass(CDSAudioBankSample::ClassId, &objectClass, CDSAudioBankSample::CreateObject);

CDSInterfaceLink audioBankSampleSource(&audioBankSampleClass, &audioSourceInterface,
    CastClassInterface<CDSAudioBankSample, IDSAudioSource>);

CDSInterfaceLink audioBankSampleReferenced(&audioBankSampleClass, &referencedInterface,
    CastClassInterface<CDSAudioBankSample, IDSReferenced>);

void CDSAudioBankSample::Read(void** handle, void* output, uint size) {
    if (!output)
        return;
    uint& offset = ByteOffset(handle);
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
    return &audioBankSampleClass;
}

void* CDSAudioBankSample::CreateObject() {
    return new CDSAudioBankSample;
}

CDSAudioBankSample::CDSAudioBankSample(IDSAudioSource* source, void** cursor, uint bytes) {
    format = source->format;
    format.byteLength = bytes;
    if (currentSound->HasAudioDevice())
        pcmData.allocate(bytes);
    source->Read(cursor, pcmData.get(), bytes);
}
