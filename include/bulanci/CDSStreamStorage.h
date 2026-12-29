#ifndef BULANCI_CDS_STREAM_STORAGE_H
#define BULANCI_CDS_STREAM_STORAGE_H

#include "CDSCollection.h"
#include "CDSChain.h"
#include "CDSCriticalSection.h"
#include "IDSStream.h"
#include "IDSStorage.h"

class CDSStreamStorage : public CDSObject, public IDSStorage, public IDSReferenced {
    longlong dataOffset;
    CDSStreamRef source;
    CDSCollection entries;
    CDSChain loaders;
    CDSCriticalSection lock;

    CDSStrmResInfo* EntryAt(int index) const {
        return static_cast<CDSStrmResInfo*>(entries.items[index]);
    }

public:
    enum { ClassId = 0xb };

    virtual CDSObject* GetOwner() { return this; }
    // !DECL 0x00401850 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x00401850 END
    // !DECL 0x00401860 BEGIN
    virtual CDSStrmResInfo* GetInfo(uint key);
    // !DECL 0x00401860 END
    // !DECL 0x00401870 BEGIN
    // !DECL 0x00401870 END
    // !DECL 0x00401890 BEGIN
    // !DECL 0x00401890 END
    // !DECL 0x004018a0 BEGIN
    // !DECL 0x004018a0 END
    // !DECL 0x004018c0 BEGIN
    virtual void ReleaseObject();
    // !DECL 0x004018c0 END
    // !DECL 0x004018f0 BEGIN
    // !DECL 0x004018f0 END
    // !DECL 0x00401900 BEGIN
    // !DECL 0x00401900 END
    // !DECL 0x004339c0 BEGIN
    virtual int GetCount();
    // !DECL 0x004339c0 END
    // !DECL 0x004339d0 BEGIN
    virtual CDSStrmResInfo* GetEntry(int index);
    // !DECL 0x004339d0 END
    // !DECL 0x00433cb0 BEGIN
    CDSStrmResInfo* FindResource(uint key);
    // !DECL 0x00433cb0 END
    // !DECL 0x00433df0 BEGIN
    CDSStreamStorage();
    // !DECL 0x00433df0 END
    // !DECL 0x00433e60 BEGIN
    virtual ~CDSStreamStorage();
    // !DECL 0x00433e60 END
    // !DECL 0x00433f00 BEGIN
    CDSStrmStgLoadingInfo* GetThreadLoader();
    // !DECL 0x00433f00 END
    // !DECL 0x00433f70 BEGIN
    CDSObject* LoadEntry(CDSStrmResInfo* info, IDSStorage* storage);
    // !DECL 0x00433f70 END
    // !DECL 0x004340f0 BEGIN
    static void* CreateObject();
    // !DECL 0x004340f0 END
    // !DECL 0x00434110 BEGIN
    virtual CDSObject* GetResource(uint key, IDSStorage* storage);
    // !DECL 0x00434110 END
    // !DECL 0x00434140 BEGIN
    virtual CDSObject* GetResourceByIndex(int index, IDSStorage* storage);
    // !DECL 0x00434140 END
    // !DECL 0x004342f0 BEGIN
    static int CompareKey(const void* first, const void* second);
    // !DECL 0x004342f0 END

    // !DECL 0x00434600 BEGIN
    // !DECL 0x00434600 END
    // !DECL 0x00401790 BEGIN
    explicit CDSStreamStorage(IDSStream* stream);
    // !DECL 0x00401790 END
    // !DECL 0x00434160 BEGIN
    void InitRootSafeStream(IDSStream* stream);
    // !DECL 0x00434160 END
};

STATIC_ASSERT(sizeof(CDSStreamStorage) == 0x60);

#endif
