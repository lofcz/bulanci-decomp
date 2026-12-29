#include "CDSStrmResInfo.h"
#include "IDSStream.h"

ClassRegEntry streamResourceInfoClass(CDSStrmResInfo::ClassId, &resourceInfoClass,
    CDSStrmResInfo::CreateObject);

void CDSStrmResInfo::Deserialize(IDSStream* stream) {
    CDSResInfo::Deserialize(stream);
    stream->ReadBytes(&streamOffset, sizeof(streamOffset));
    stream->ReadBytes(&storedSize, sizeof(storedSize));
}

void CDSStrmResInfo::Serialize(IDSStream* stream) {
    CDSResInfo::Serialize(stream);
    stream->WriteBytes(&streamOffset, sizeof(streamOffset));
    stream->WriteBytes(&storedSize, sizeof(storedSize));
}

ClassRegEntry* CDSStrmResInfo::GetObjectClassTable() {
    return &streamResourceInfoClass;
}

void* CDSStrmResInfo::CreateObject() {
    return new CDSStrmResInfo;
}
