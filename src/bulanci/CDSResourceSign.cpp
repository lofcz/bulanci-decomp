#include "CDSResourceSign.h"
#include "CDSClassRegistry.h"

// !FUNC 0x0047d1d0 BEGIN
ClassRegEntry resourceSignClass(CDSResourceSign::ClassId, &objectClass, CDSResourceSign::CreateObject);
// !FUNC 0x0047d1d0 END

// !FUNC 0x0047ea10 BEGIN
// !FUNC 0x0047ea10 END

// !FUNC 0x0047d200 BEGIN
CDSInterfaceLink signatureStreamable(&resourceSignClass, &streamableInterface,
    CastClassInterface<CDSResourceSign, IDSStreamable>);
// !FUNC 0x0047d200 END

// !FUNC 0x0047ea20 BEGIN
// !FUNC 0x0047ea20 END

// !FUNC 0x0047d230 BEGIN
CDSInterfaceLink signatureResource(&resourceSignClass, &resourceInterface,
    CastClassInterface<CDSResourceSign, IDSResource>);
// !FUNC 0x0047d230 END

// !FUNC 0x0047ea30 BEGIN
// !FUNC 0x0047ea30 END

// !FUNC 0x0047d260 BEGIN
CDSInterfaceLink signatureReferenced(&resourceSignClass, &referencedInterface,
    CastClassInterface<CDSResourceSign, IDSReferenced>);
// !FUNC 0x0047d260 END

// !FUNC 0x0047ea40 BEGIN
// !FUNC 0x0047ea40 END

// !FUNC 0x00434240 BEGIN
// !FUNC 0x00434240 END
