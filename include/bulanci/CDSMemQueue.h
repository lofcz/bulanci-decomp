#ifndef _C_D_S_MEM_QUEUE
#define _C_D_S_MEM_QUEUE

#include "CDSObject.h"
#include "IDSStream.h"

struct QueueCriticalSection;

class CDSMemQueue : public CDSObject {
    int readIndex, writeIndex;
    int capacity, used;
    int growth;
    QueueCriticalSection* criticalSection;
    uchar* buffer;

public:
	// !DECL 0x0043c1d0 BEGIN
	/* 43C1D0 */ void Init(int increment);
	// !DECL 0x0043c1d0 END
	// !DECL 0x0043c1f0 BEGIN
	/* 43C1F0 */ void Lock();
	// !DECL 0x0043c1f0 END
	// !DECL 0x0043c200 BEGIN
	/* 43C200 */ void Unlock();
	// !DECL 0x0043c200 END
	// !DECL 0x0043c210 BEGIN
	/* 43C210 */ void Read(void* destination, int length);
	// !DECL 0x0043c210 END
	// !DECL 0x0043c2e0 BEGIN
	/* 43C2E0 */ void Skip(int length);
	// !DECL 0x0043c2e0 END
	// !DECL 0x0043c380 BEGIN
	/* 43C380 */ void Reset();
	// !DECL 0x0043c380 END
	// !DECL 0x0043c450 BEGIN
	/* 43C450 */ void Resize(int minimum);
	// !DECL 0x0043c450 END
	// !DECL 0x0043c590 BEGIN
	/* 43C590 */ void Configure(int initialSize, int increment, bool synchronized);
	// !DECL 0x0043c590 END
	// !DECL 0x0043c620 BEGIN
	/* 43C620 */ void Write(const void* data, int length);
	// !DECL 0x0043c620 END
	// !DECL 0x0043c6f0 BEGIN
	/* 43C6F0 */ void AppendStream(IDSStream* stream, int length);
	// !DECL 0x0043c6f0 END
	// !DECL 0x0043c3a0 BEGIN
	/* 43C3A0 */ CDSMemQueue* CDSMemQueue_InitDefault();
	// !DECL 0x0043c3a0 END
	// !DECL 0x0043c3c0 BEGIN
	/* 43C3C0 */ uchar* CDSMemQueue_GetTypeInfo();
	// !DECL 0x0043c3c0 END
	// !DECL 0x0043c3d0 BEGIN
	/* 43C3D0 */ uchar CDSMemQueue_dtor(uint* param_1);
	// !DECL 0x0043c3d0 END
	// !DECL 0x0043c570 BEGIN
	/* 43C570 */ void* CDSMemQueue_ScalarDeletingDtor(uchar param_1);
	// !DECL 0x0043c570 END
};
STATIC_ASSERT(sizeof(CDSMemQueue) == 0x20);

#endif
