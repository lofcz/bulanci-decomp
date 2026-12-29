#ifndef _C_D_S_DIRECT_PLAY_SENDER
#define _C_D_S_DIRECT_PLAY_SENDER

#include "CDSMemQueue.h"

struct DirectPlayConnection;

class CDSDirectPlaySender : public CDSObject {
    uchar thread[0x14];
    CDSMemQueue queue;
    void* scratch;
    uint scratchCapacity;
    HANDLE wakeEvent;
    bool stopping;
    DirectPlayConnection* connection;
    uint playerId;
public:
	// !DECL 0x0043abc0 BEGIN
	/* 43ABC0 */ void Unbind();
	// !DECL 0x0043abc0 END
	// !DECL 0x0043b550 BEGIN
	/* 43B550 */ void EnsureScratchBuffer(uint length);
	// !DECL 0x0043b550 END
	// !DECL 0x0043b680 BEGIN
	/* 43B680 */ void EnqueueSend(const void* data, uint length);
	// !DECL 0x0043b680 END
	// !DECL 0x0043aba0 BEGIN
	/* 43ABA0 */ void Bind(DirectPlayConnection* peer, uint player);
	// !DECL 0x0043aba0 END
	// !DECL 0x0043ad20 BEGIN
	/* 43AD20 */ void CDSDirectPlaySender_ThreadEntry(uchar param_1);
	// !DECL 0x0043ad20 END
	// !DECL 0x0043b120 BEGIN
	/* 43B120 */ uchar* CDSDirectPlaySender_GetTypeID_thunk();
	// !DECL 0x0043b120 END
	// !DECL 0x0043b130 BEGIN
	/* 43B130 */ uchar* CDSDirectPlaySender_GetTypeID();
	// !DECL 0x0043b130 END
	// !DECL 0x0043b140 BEGIN
	/* 43B140 */ uchar CDSDirectPlaySender_scalar_deleting_dtor_thunk(uchar param_1);
	// !DECL 0x0043b140 END
	// !DECL 0x0043b150 BEGIN
	/* 43B150 */ void CDSDirectPlaySender_dtor_body(uchar param_1);
	// !DECL 0x0043b150 END
	// !DECL 0x0043b530 BEGIN
	/* 43B530 */ void* CDSDirectPlaySender_scalar_deleting_dtor(uchar param_1);
	// !DECL 0x0043b530 END
};
STATIC_ASSERT(sizeof(CDSDirectPlaySender) == 0x50);

#endif
