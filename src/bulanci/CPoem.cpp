#include "CPoem.h"
#include "CDSClassRegistry.h"
#include "CDSGZipStream.h"

ClassRegEntry poemClass(CPoem::ClassId, &objectClass, CPoem::CreateObject);

CDSInterfaceLink poemReferenced(&poemClass, &referencedInterface,
    CastClassInterface<CPoem, IDSReferenced>);

CDSInterfaceLink poemResource(&poemClass, &resourceInterface,
    CastClassInterface<CPoem, IDSResource>);

CDSInterfaceLink poemStreamable(&poemClass, &streamableInterface,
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
    return &poemClass;
}

void CPoem::Serialize(IDSStream* stream) {
    stream->WriteString(text);
}

void* CPoem::CreateObject() {
    return new CPoem;
}
