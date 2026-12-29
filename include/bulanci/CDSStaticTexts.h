#ifndef _C_D_S_STATIC_TEXTS
#define _C_D_S_STATIC_TEXTS

#include "IDSInterface.h"

// RTTI lists IDSTexts only as a base of CDSStaticTexts.
class __declspec(novtable) IDSTexts : public IDSInterface {
protected:
    int count;
    const wchar_t** texts;
    IDSTexts() : count(0), texts(0) {}
public:
    // !DECL 0x00428870 BEGIN
    virtual CDSClassRegistry* GetInterfaceTypeInfo();
    // !DECL 0x00428870 END
};

class CDSStaticTexts : public CDSObject, public IDSTexts {
public:
    virtual CDSObject* GetOwner();
    virtual void ReleaseObject();
    // !DECL 0x00428880 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x00428880 END
    // !DECL 0x0042eeb0 BEGIN
    static CDSStaticTexts* CreateObject();
    // !DECL 0x0042eeb0 END
};

STATIC_ASSERT(sizeof(CDSStaticTexts) == 0x10);
#endif
