#pragma once

#include "IDSInterface.h"
#include "GameText.h"

class __declspec(novtable) IDSTexts : public IDSInterface {
protected:
    const wchar_t** texts;
    int count;
    IDSTexts(const wchar_t** table, int size) : texts(table), count(size) {}

public:
    DS_DECLARE_INTERFACE(8);
    const wchar_t* operator[](uint index) const { return texts[index]; }
    virtual CDSClassRegistry* GetInterfaceTypeInfo();
};

class CDSStaticTexts : public CDSObject, public IDSTexts {
    static CDSInterfaceLink textsLink;

public:
    DS_DECLARE_CLASS(8);
    CDSStaticTexts(const wchar_t** table = 0, int size = 0) : IDSTexts(table, size) {}
    virtual CDSObject* GetOwner() { return this; }
    virtual void ReleaseObject() { delete this; }
    virtual ClassRegEntry* GetObjectClassTable();
};

extern CDSStaticTexts gameTexts;

C_ASSERT(sizeof(CDSStaticTexts) == 0x10);
