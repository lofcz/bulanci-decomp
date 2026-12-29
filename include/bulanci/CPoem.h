#ifndef BULANCI_C_POEM_H
#define BULANCI_C_POEM_H

#include "CDSResInfo.h"
#include "CDsString.h"

extern ClassRegEntry poemClass;

class CPoem : public CDSObject, public IDSReferenced,
              public IDSResource, public IDSStreamable {
    CDsString text;

public:
    enum { ClassId = 2043 };
    const wchar_t* GetText() const { return text.c_str(); }

    virtual CDSObject* GetOwner();
    virtual void ReleaseObject();
    // !DECL 0x00409100 BEGIN
    virtual void Deserialize(IDSStream* stream);
    // !DECL 0x00409100 END
    // !DECL 0x00409870 BEGIN
    virtual void Serialize(IDSStream* stream);
    // !DECL 0x00409870 END

    // !DECL 0x00409420 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x00409420 END
    // !DECL 0x00409430 BEGIN
    // !DECL 0x00409430 END
    // !DECL 0x00409440 BEGIN
    // !DECL 0x00409440 END
    // !DECL 0x00409460 BEGIN
    // !DECL 0x00409460 END
    // !DECL 0x004094a0 BEGIN
    // !DECL 0x004094a0 END
    // !DECL 0x00409ab0 BEGIN
    static void* CreateObject();
    // !DECL 0x00409ab0 END
    // !DECL 0x00409af0 BEGIN
    // !DECL 0x00409af0 END
};

STATIC_ASSERT(sizeof(CPoem) == 0x1c);

#endif
