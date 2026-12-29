#ifndef _C_D_S_STREAM_STORAGE
#define _C_D_S_STREAM_STORAGE

#include "CDSCollection.h"
#include "CDSChain.h"
#include "CDSCriticalSection.h"
#include "IDSStream.h"
#include "IDSStorage.h"

class CDSStreamStorage : public CDSObject::VirtualBase, public IDSStorage, public IDSReferenced {
    longlong dataOffset;
    CDSStreamRef source;
    CDSCollection entries;
    CDSChain loaders;
    CDSCriticalSection lock;
public:
    virtual CDSObject* GetOwner() { return reinterpret_cast<CDSObject*>(this); }
	// !DECL 0x00401850 BEGIN
	/* 401850 */ virtual char** GetObjectClassTable();
	// !DECL 0x00401850 END
	// !DECL 0x00401860 BEGIN
	/* 401860 */ virtual CDSStrmResInfo* GetInfo(uint key);
	// !DECL 0x00401860 END
	// !DECL 0x004018c0 BEGIN
	/* 4018C0 */ virtual void ReleaseObject();
	// !DECL 0x004018c0 END
	// !DECL 0x004339c0 BEGIN
	/* 4339C0 */ virtual int GetCount();
	// !DECL 0x004339c0 END
	// !DECL 0x004339d0 BEGIN
	/* 4339D0 */ virtual CDSStrmResInfo* GetEntry(int index);
	// !DECL 0x004339d0 END
	// !DECL 0x00433cb0 BEGIN
	/* 433CB0 */ CDSStrmResInfo* FindResource(uint key);
	// !DECL 0x00433cb0 END
	// !DECL 0x00433e60 BEGIN
	/* 433E60 */ virtual ~CDSStreamStorage();
	// !DECL 0x00433e60 END
	// !DECL 0x00433f00 BEGIN
	/* 433F00 */ CDSStrmStgLoadingInfo* GetThreadLoader();
	// !DECL 0x00433f00 END
	// !DECL 0x00433f70 BEGIN
	/* 433F70 */ CDSRegisteredObject* LoadEntry(CDSStrmResInfo* info, IDSStorage* storage);
	// !DECL 0x00433f70 END
	// !DECL 0x00434110 BEGIN
	/* 434110 */ virtual CDSRegisteredObject* GetResource(uint key, IDSStorage* storage);
	// !DECL 0x00434110 END
	// !DECL 0x00434140 BEGIN
	/* 434140 */ virtual CDSRegisteredObject* GetResourceByIndex(int index, IDSStorage* storage);
	// !DECL 0x00434140 END
	// !DECL 0x004342f0 BEGIN
	/* 4342F0 */ static int CompareKey(const void* first, const void* second);
	// !DECL 0x004342f0 END

	// !DECL 0x00401790 BEGIN
	/* 401790 */ explicit CDSStreamStorage(IDSStream* stream);
	// !DECL 0x00401790 END
	// !DECL 0x00434160 BEGIN
	/* 434160 */ void InitRootSafeStream(IDSStream* stream);
	// !DECL 0x00434160 END
};

STATIC_ASSERT(sizeof(CDSStreamStorage) == 0x60);

#endif
