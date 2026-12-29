#include "CPoem.h"
#include "CDSClassRegistry.h"
#include "CDSGZipStream.h"

// !FUNC 0x0047b350 BEGIN
ClassRegEntry poemClass(CPoem::ClassId, &objectClass, CPoem::CreateObject);
// !FUNC 0x0047b350 END

// !FUNC 0x0047df60 BEGIN
// !FUNC 0x0047df60 END

// !FUNC 0x0047b380 BEGIN
CDSInterfaceLink poemReferenced(&poemClass, &referencedInterface,
    CastClassInterface<CPoem, IDSReferenced>);
// !FUNC 0x0047b380 END

// !FUNC 0x0047df70 BEGIN
// !FUNC 0x0047df70 END

// !FUNC 0x0047b3b0 BEGIN
CDSInterfaceLink poemResource(&poemClass, &resourceInterface,
    CastClassInterface<CPoem, IDSResource>);
// !FUNC 0x0047b3b0 END

// !FUNC 0x0047df80 BEGIN
// !FUNC 0x0047df80 END

// !FUNC 0x0047b3e0 BEGIN
CDSInterfaceLink poemStreamable(&poemClass, &streamableInterface,
    CastClassInterface<CPoem, IDSStreamable>);
// !FUNC 0x0047b3e0 END

// !FUNC 0x0047df90 BEGIN
// !FUNC 0x0047df90 END

CDSObject* CPoem::GetOwner() {
    return this;
}

void CPoem::ReleaseObject() {
    ReleaseRef();
}

// !FUNC 0x00409020 BEGIN
// !FUNC 0x00409020 END

// !FUNC 0x00409100 BEGIN
void CPoem::Deserialize(IDSStream* stream) {
    text.Read(stream);
}
// !FUNC 0x00409100 END

// !FUNC 0x00409420 BEGIN
ClassRegEntry* CPoem::GetObjectClassTable() {
    return &poemClass;
}
// !FUNC 0x00409420 END

// !FUNC 0x00409430 BEGIN
// !FUNC 0x00409430 END

// !FUNC 0x00409440 BEGIN
// !FUNC 0x00409440 END

// !FUNC 0x00409460 BEGIN
// !FUNC 0x00409460 END

// !FUNC 0x004094a0 BEGIN
// !FUNC 0x004094a0 END

// !FUNC 0x00409870 BEGIN
void CPoem::Serialize(IDSStream* stream) {
    stream->WriteString(text);
}
// !FUNC 0x00409870 END

// !FUNC 0x00409ab0 BEGIN
void* CPoem::CreateObject() {
    return new CPoem;
}
// !FUNC 0x00409ab0 END

// !FUNC 0x00409af0 BEGIN
// !FUNC 0x00409af0 END

