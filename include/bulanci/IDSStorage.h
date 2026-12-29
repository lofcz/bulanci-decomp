#pragma once

#include "IDSInterface.h"

class CDSStrmResInfo;

class __declspec(novtable) IDSStorage : public IDSInterface {
public:
    enum { InterfaceId = 10 };
    static CDSClassRegistry interfaceInfo;

    virtual CDSClassRegistry* GetInterfaceTypeInfo();
    virtual CDSObject* GetResource(uint key, IDSStorage* storage) = 0;
    virtual CDSObject* GetResourceByIndex(int index, IDSStorage* storage) = 0;
    virtual int GetCount() = 0;
    virtual CDSStrmResInfo* GetEntry(int index) = 0;
    virtual CDSStrmResInfo* GetInfo(uint key) = 0;

    template<class T>
    T* GetResourceAs(const uint& key, IDSStorage* storage = NULL) {
        return static_cast<T*>(GetResource(key, storage));
    }
};

STATIC_ASSERT(sizeof(IDSStorage) == 4);
