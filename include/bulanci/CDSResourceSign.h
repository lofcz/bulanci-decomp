#pragma once

#include "CDSResInfo.h"
#include "CDate.h"
#include "CDsString.h"

class CDSResourceSign : public CDSObject, public IDSStreamable,
                        public IDSResource, public IDSReferenced {
    static CDSInterfaceLink streamableLink;
    static CDSInterfaceLink resourceLink;
    static CDSInterfaceLink referencedLink;

    struct SignatureDate : public CDate {
        SignatureDate() { SetDate(0, 1, 1); }
    } date;
    CDsString author;
    CDsString description;
    uchar signatureFlags;
public:
    enum { ClassId = 0x5e };
    static ClassRegEntry classInfo;

    const CDate& GetDate() const { return date; }
    virtual CDSObject* GetOwner() { return this; }
    virtual void Serialize(IDSStream* stream);
    virtual void Deserialize(IDSStream* stream);
    CDSResourceSign();
    virtual ClassRegEntry* GetObjectClassTable();
    virtual void ReleaseObject();
    static void* CreateObject();
};

STATIC_ASSERT(sizeof(CDSResourceSign) == 0x28);
