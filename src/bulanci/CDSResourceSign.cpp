#include "CDSResourceSign.h"
#include "CDSClassRegistry.h"

ClassRegEntry CDSResourceSign::classInfo(ClassId, &CDSObject::classInfo, CreateObject);

CDSInterfaceLink signatureStreamable(&CDSResourceSign::classInfo, &IDSStreamable::interfaceInfo,
    CastClassInterface<CDSResourceSign, IDSStreamable>);

CDSInterfaceLink signatureResource(&CDSResourceSign::classInfo, &IDSResource::interfaceInfo,
    CastClassInterface<CDSResourceSign, IDSResource>);

CDSInterfaceLink signatureReferenced(&CDSResourceSign::classInfo, &IDSReferenced::interfaceInfo,
    CastClassInterface<CDSResourceSign, IDSReferenced>);
