#include "CDSGZipStream.h"
#include "CPoem.h"
#include "CDSClassRegistry.h"

ClassRegEntry CPoem::classInfo(ClassId, &CDSObject::classInfo, CreateObject);

CDSInterfaceLink CPoem::referencedLink(&classInfo, &IDSReferenced::interfaceInfo,
    CastClassInterface<CPoem, IDSReferenced>);

CDSInterfaceLink CPoem::resourceLink(&classInfo, &IDSResource::interfaceInfo,
    CastClassInterface<CPoem, IDSResource>);

CDSInterfaceLink CPoem::streamableLink(&classInfo, &IDSStreamable::interfaceInfo,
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
