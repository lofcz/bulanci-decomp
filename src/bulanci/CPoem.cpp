#include "CDSGZipStream.h"
#include "CPoem.h"
#include "CDSClassRegistry.h"

DS_IMPLEMENT_CLASS(CPoem, CDSObject);
DS_IMPLEMENT_INTERFACE(CPoem, IDSReferenced, referencedLink);
DS_IMPLEMENT_INTERFACE(CPoem, IDSResource, resourceLink);
DS_IMPLEMENT_INTERFACE(CPoem, IDSStreamable, streamableLink);

CDSObject* CPoem::GetOwner() {
    return this;
}

void CPoem::ReleaseObject() {
    ReleaseRef();
}

void CPoem::Deserialize(IDSStream* stream) {
    text.Read(stream);
}

void CPoem::Serialize(IDSStream* stream) {
    stream->WriteString(text);
}
