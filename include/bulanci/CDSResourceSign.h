#ifndef BULANCI_CDS_RESOURCE_SIGN_H
#define BULANCI_CDS_RESOURCE_SIGN_H

#include "CDSResInfo.h"
#include "CDate.h"
#include "CDsString.h"

class CDSResourceSign : public CDSObject, public IDSStreamable,
                        public IDSResource, public IDSReferenced {
    struct SignatureDate : public CDate {
        SignatureDate() { SetDate(0, 1, 1); }
    } date;
    CDsString author;
    CDsString description;
    uchar signatureFlags;

public:
    enum { ClassId = 0x5e };

    const CDate& GetDate() const { return date; }
    virtual CDSObject* GetOwner() { return this; }
    // !DECL 0x00434310 BEGIN
    virtual void Serialize(IDSStream* stream);
    // !DECL 0x00434310 END
    // !DECL 0x004343a0 BEGIN
    virtual void Deserialize(IDSStream* stream);
    // !DECL 0x004343a0 END
    // !DECL 0x00434540 BEGIN
    CDSResourceSign();
    // !DECL 0x00434540 END
    // !DECL 0x004345c0 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x004345c0 END
    // !DECL 0x004345d0 BEGIN
    // !DECL 0x004345d0 END
    // !DECL 0x004345e0 BEGIN
    // !DECL 0x004345e0 END
    // !DECL 0x004345f0 BEGIN
    // !DECL 0x004345f0 END
    // !DECL 0x00434610 BEGIN
    virtual void ReleaseObject();
    // !DECL 0x00434610 END
    // !DECL 0x00434640 BEGIN
    // !DECL 0x00434640 END
    // !DECL 0x00434650 BEGIN
    // !DECL 0x00434650 END
    // !DECL 0x00434660 BEGIN
    // !DECL 0x00434660 END
    // !DECL 0x00434670 BEGIN
    // !DECL 0x00434670 END
    // !DECL 0x00434930 BEGIN
    static void* CreateObject();
    // !DECL 0x00434930 END
    // !DECL 0x004349a0 BEGIN
    // !DECL 0x004349a0 END
};

STATIC_ASSERT(sizeof(CDSResourceSign) == 0x28);

#endif
