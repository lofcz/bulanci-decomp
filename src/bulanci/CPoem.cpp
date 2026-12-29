#include "CPoem.h"
#include "CDSClassRegistry.h"
#include "CDSGZipStream.h"

ClassRegEntry CPoem::classInfo(ClassId, &CDSObject::classInfo, CreateObject);

CDSInterfaceLink poemReferenced(&CPoem::classInfo, &IDSReferenced::interfaceInfo,
    CastClassInterface<CPoem, IDSReferenced>);

CDSInterfaceLink poemResource(&CPoem::classInfo, &IDSResource::interfaceInfo,
    CastClassInterface<CPoem, IDSResource>);

CDSInterfaceLink poemStreamable(&CPoem::classInfo, &IDSStreamable::interfaceInfo,
    CastClassInterface<CPoem, IDSStreamable>);

CDSObject* CPoem::GetOwner() {
    return this;
}

void CPoem::ReleaseObject() {
    ReleaseRef();
}

void CPoem::Deserialize(IDSStream* stream) {
    text.Read(stream);
}

ClassRegEntry* CPoem::GetObjectClassTable() {
    return &classInfo;
}

void CPoem::Serialize(IDSStream* stream) {
    stream->WriteString(text);
}

void* CPoem::CreateObject() {
    return new CPoem;
}
