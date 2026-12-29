#pragma once

#include "CDSCollection.h"
#include "CDSChain.h"
#include "CDSCriticalSection.h"
#include "IDSStream.h"
#include "IDSStorage.h"

class CDSStrmResInfo;
class CDSStrmStgLoadingInfo;

class CDSStreamStorage : public CDSObject, public IDSStorage, public IDSReferenced {
    static CDSInterfaceLink storageLink;
    static CDSInterfaceLink referencedLink;

    longlong dataOffset;
    CDSStreamRef source;
    CDSCollection entries;
    CDSChain loaders;
    CDSCriticalSection lock;

    CDSStrmResInfo* EntryAt(int index) const {
        return entries.Get<CDSStrmResInfo>(index);
    }
public:
    enum { ClassId = 0xb };
    static ClassRegEntry classInfo;

    virtual CDSObject* GetOwner() { return this; }
    virtual ClassRegEntry* GetObjectClassTable();
    virtual CDSStrmResInfo* GetInfo(uint key);
    virtual void ReleaseObject();
    virtual int GetCount();
    virtual CDSStrmResInfo* GetEntry(int index);
    CDSStrmResInfo* FindResource(uint key);
    CDSStreamStorage();
    virtual ~CDSStreamStorage();
    CDSStrmStgLoadingInfo* GetThreadLoader();
    CDSObject* LoadEntry(CDSStrmResInfo* info, IDSStorage* storage);
    static void* CreateObject();
    virtual CDSObject* GetResource(uint key, IDSStorage* storage);
    virtual CDSObject* GetResourceByIndex(int index, IDSStorage* storage);
    static int CompareKey(const void* first, const void* second);

    explicit CDSStreamStorage(IDSStream* stream);
    void InitRootSafeStream(IDSStream* stream);
};

STATIC_ASSERT(sizeof(CDSStreamStorage) == 0x60);
