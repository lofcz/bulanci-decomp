#include "CDSResourceSign.h"
#include "CDSClassRegistry.h"

ClassRegEntry resourceSignClass(CDSResourceSign::ClassId, &objectClass, CDSResourceSign::CreateObject);

CDSInterfaceLink signatureStreamable(&resourceSignClass, &streamableInterface,
    CastClassInterface<CDSResourceSign, IDSStreamable>);

CDSInterfaceLink signatureResource(&resourceSignClass, &resourceInterface,
    CastClassInterface<CDSResourceSign, IDSResource>);

CDSInterfaceLink signatureReferenced(&resourceSignClass, &referencedInterface,
    CastClassInterface<CDSResourceSign, IDSReferenced>);
