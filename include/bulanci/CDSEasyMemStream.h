#ifndef _C_D_S_EASY_MEM_STREAM
#define _C_D_S_EASY_MEM_STREAM

#include "IDSStream.h"
#include "CDSHeapBuffer.h"

// The IDSStream subobject starts at +0xc in the hierarchy at 0x4a01f0.
class CDSEasyMemStream : public CDSObject::VirtualBase, public IDSReferenced, public IDSStream {
    int position;
    int size;
    int capacity;
    int growth;
    int start;
    CDSHeapBuffer buffer;

public:
	// !DECL 0x00409170 BEGIN
	/* 409170 */ void* CDSEasyMemStream_ctor(int initialCapacity, int growthStep);
	// !DECL 0x00409170 END
	// !DECL 0x004091f0 BEGIN
	/* 4091F0 */ uchar* CDSEasyMemStream_GetTypeInfo();
	// !DECL 0x004091f0 END
	// !DECL 0x00409200 BEGIN
	/* 409200 */ virtual void Close();
	// !DECL 0x00409200 END
	// !DECL 0x00409220 BEGIN
	/* 409220 */ virtual longlong GetSize();
	// !DECL 0x00409220 END
	// !DECL 0x00409230 BEGIN
	/* 409230 */ virtual longlong TellPosition();
	// !DECL 0x00409230 END
	// !DECL 0x004307f0 BEGIN
	/* 4307F0 */ virtual void ReadBytes(void* data, uint count);
	// !DECL 0x004307f0 END
	// !DECL 0x004308c0 BEGIN
	/* 4308C0 */ virtual void WriteBytes(const void* data, uint count);
	// !DECL 0x004308c0 END
	// !DECL 0x00430980 BEGIN
	/* 430980 */ virtual void Seek(longlong offset, int mode);
	// !DECL 0x00430980 END
	// !DECL 0x004309f0 BEGIN
	/* 4309F0 */ virtual void SetSize(longlong length);
	// !DECL 0x004309f0 END
	// !DECL 0x00409240 BEGIN
	/* 409240 */ uchar CDSEasyMemStream_ScalarDeletingDtor_thunk_Sub4(uchar param_1);
	// !DECL 0x00409240 END
	// !DECL 0x00409250 BEGIN
	/* 409250 */ uchar CDSEasyMemStream_ScalarDeletingDtor_thunk(uchar param_1);
	// !DECL 0x00409250 END
	// !DECL 0x00409270 BEGIN
	/* 409270 */ void CDSEasyMemStream_dtor();
	// !DECL 0x00409270 END
	// !DECL 0x004092f0 BEGIN
	/* 4092F0 */ void* CDSEasyMemStream_ScalarDeletingDtor(uchar param_1);
	// !DECL 0x004092f0 END
	// !DECL 0x004306c0 BEGIN
	/* 4306C0 */ void ReleaseBackingBuffer();
	// !DECL 0x004306c0 END
	// !DECL 0x004306e0 BEGIN
	/* 4306E0 */ void CDSEasyMemStream_EnsureCapacity(int required);
	// !DECL 0x004306e0 END
	// !DECL 0x00430a40 BEGIN
	/* 430A40 */ virtual CDsString GetStreamName();
	// !DECL 0x00430a40 END
	// !DECL 0x00430d60 BEGIN
	/* 430D60 */ void CDSEasyMemStream_InitBackingBuffer(int initialCapacity, int growthStep);
	// !DECL 0x00430d60 END
	// !DECL 0x00430db0 BEGIN
	/* 430DB0 */ virtual void LockRegion(longlong offset, longlong length);
	// !DECL 0x00430db0 END
	// !DECL 0x00430dc0 BEGIN
	/* 430DC0 */ virtual void UnlockRegion(longlong offset, longlong length);
	// !DECL 0x00430dc0 END
};

STATIC_ASSERT(sizeof(CDSEasyMemStream) == 0x2c);

#endif
