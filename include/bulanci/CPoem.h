#pragma once

#include "CDSResInfo.h"
#include "CDsString.h"

class CPoem : public CDSObject, public IDSReferenced,
              public IDSResource, public IDSStreamable {
    static CDSInterfaceLink referencedLink;
    static CDSInterfaceLink resourceLink;
    static CDSInterfaceLink streamableLink;

    CDsString text;
public:
    enum { ClassId = 2043 };
    static ClassRegEntry classInfo;
    const wchar_t* GetText() const { return text.c_str(); }

    virtual CDSObject* GetOwner();
    virtual void ReleaseObject();
    virtual void Deserialize(IDSStream* stream);
    virtual void Serialize(IDSStream* stream);

    virtual ClassRegEntry* GetObjectClassTable();
    static void* CreateObject();
};

STATIC_ASSERT(sizeof(CPoem) == 0x1c);
