#ifndef BULANCI_IDS_STORAGE_H
#define BULANCI_IDS_STORAGE_H

#include "IDSInterface.h"

class __declspec(novtable) IDSStorage : public IDSInterface {
public:
    enum { InterfaceId = 10 };

    // !DECL 0x004018b0 BEGIN
    virtual CDSClassRegistry* GetInterfaceTypeInfo();
    // !DECL 0x004018b0 END
    virtual CDSObject* GetResource(uint key, IDSStorage* storage) = 0;
    virtual CDSObject* GetResourceByIndex(int index, IDSStorage* storage) = 0;
    virtual int GetCount() = 0;
    virtual CDSStrmResInfo* GetEntry(int index) = 0;
    virtual CDSStrmResInfo* GetInfo(uint key) = 0;
};

STATIC_ASSERT(sizeof(IDSStorage) == 4);

#endif
