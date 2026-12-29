#ifndef BULANCI_IDS_STORAGE_H
#define BULANCI_IDS_STORAGE_H

#include "IDSInterface.h"

// 0x4ae2f0 occurs only in derived class hierarchies. The storage table
// at 0x47f7a4 exposes both lookup by resource key and lookup by index.
class __declspec(novtable) IDSStorage : public IDSInterface {
public:
    // !DECL 0x004018b0 BEGIN
    /* 4018B0 */ virtual CDSClassRegistry* GetInterfaceTypeInfo();
    // !DECL 0x004018b0 END
    virtual CDSObject* GetResource(uint key, IDSStorage* storage) = 0;
    virtual CDSObject* GetResourceByIndex(int index, IDSStorage* storage) = 0;
    virtual int GetCount() = 0;
    virtual CDSStrmResInfo* GetEntry(int index) = 0;
    virtual CDSStrmResInfo* GetInfo(uint key) = 0;
};

STATIC_ASSERT(sizeof(IDSStorage) == 4);

#endif
