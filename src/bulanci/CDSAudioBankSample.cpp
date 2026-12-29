#include "CDSAudioBankSample.h"
#include "CDSClassRegistry.h"
#include "CDSDirectSound.h"
#include <string.h>

DS_IMPLEMENT_CLASS(CDSAudioBankSample, CDSObject);
DS_IMPLEMENT_INTERFACE(CDSAudioBankSample, IDSAudioSource, audioSourceLink);
DS_IMPLEMENT_INTERFACE(CDSAudioBankSample, IDSReferenced, referencedLink);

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

CDSAudioBankSample::CDSAudioBankSample(IDSAudioSource* source, Handle& cursor, uint bytes) {
    format = source->format;
    format.byteLength = bytes;
    if (directSound->HasAudioDevice())
        pcmData.allocate(bytes);
    source->Read(cursor, pcmData.get(), bytes);
}
