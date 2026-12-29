#include "CDSStrmResInfo.h"
#include "IDSStream.h"

ClassRegEntry CDSStrmResInfo::classInfo(ClassId, &CDSResInfo::classInfo,
    CreateObject);

void CDSStrmResInfo::Deserialize(IDSStream* stream) {
    CDSResInfo::Deserialize(stream);
    stream->ReadBytes(&streamOffset, sizeof(streamOffset));
    stream->ReadBytes(&payloadSize, sizeof(payloadSize));
}

void CDSStrmResInfo::Serialize(IDSStream* stream) {
    CDSResInfo::Serialize(stream);
    stream->WriteBytes(&streamOffset, sizeof(streamOffset));
    stream->WriteBytes(&payloadSize, sizeof(payloadSize));
}

ClassRegEntry* CDSStrmResInfo::GetObjectClassTable() {
    return &classInfo;
}

void* CDSStrmResInfo::CreateObject() {
    return new CDSStrmResInfo;
}
