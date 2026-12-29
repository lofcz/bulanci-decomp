#include "CDSResourceSign.h"
#include "CDSClassRegistry.h"

ClassRegEntry CDSResourceSign::classInfo(ClassId, &CDSObject::classInfo, CreateObject);

CDSInterfaceLink CDSResourceSign::streamableLink(&classInfo, &IDSStreamable::interfaceInfo,
    CastClassInterface<CDSResourceSign, IDSStreamable>);

CDSInterfaceLink CDSResourceSign::resourceLink(&classInfo, &IDSResource::interfaceInfo,
    CastClassInterface<CDSResourceSign, IDSResource>);

CDSInterfaceLink CDSResourceSign::referencedLink(&classInfo, &IDSReferenced::interfaceInfo,
    CastClassInterface<CDSResourceSign, IDSReferenced>);
