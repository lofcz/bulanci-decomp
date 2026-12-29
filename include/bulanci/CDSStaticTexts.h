#ifndef _C_D_S_STATIC_TEXTS
#define _C_D_S_STATIC_TEXTS

#include "IDSInterface.h"

// RTTI lists IDSTexts only as a base of CDSStaticTexts.
class __declspec(novtable) IDSTexts : public IDSInterface {
protected:
    const wchar_t** texts;
    int count;
    IDSTexts(const wchar_t** table, int size) : texts(table), count(size) {}
public:
    const wchar_t* operator[](uint index) const { return texts[index]; }
    // !DECL 0x00428870 BEGIN
    virtual CDSClassRegistry* GetInterfaceTypeInfo();
    // !DECL 0x00428870 END
};

class CDSStaticTexts : public CDSObject, public IDSTexts {
public:
    CDSStaticTexts(const wchar_t** table = 0, int size = 0) : IDSTexts(table, size) {}
    virtual CDSObject* GetOwner() { return this; }
    virtual void ReleaseObject() { delete this; }
    // !DECL 0x00428880 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x00428880 END
    // !DECL 0x0042eeb0 BEGIN
    static void* CreateObject();
    // !DECL 0x0042eeb0 END
};

extern CDSStaticTexts gameTexts;

STATIC_ASSERT(sizeof(CDSStaticTexts) == 0x10);
#endif
