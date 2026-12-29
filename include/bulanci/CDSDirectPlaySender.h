#pragma once

#include "CDSMemQueue.h"
#include "CDSHeapBuffer.h"
#include "CDSWorkingThread.h"

struct DirectPlayConnection;

class CDSDirectPlaySender : public CDSObject, public IDSRunnable {
    CDSMemQueue queue;
    CDSHeapBuffer scratch;
    uint scratchCapacity;
    HANDLE wakeEvent;
    bool stopping;
    DirectPlayConnection* connection;
    uint playerId;
public:
    virtual CDSObject* GetOwner();
    virtual void ReleaseObject();
    CDSDirectPlaySender();
    void Unbind();
    void EnsureScratchBuffer(uint length);
    void EnqueueSend(const void* data, uint length);
    void Bind(DirectPlayConnection* peer, uint player);
    virtual void Run();
    virtual ClassRegEntry* GetObjectClassTable();
    virtual ~CDSDirectPlaySender();
    static void* __cdecl CreateObject();
};
STATIC_ASSERT(sizeof(CDSDirectPlaySender) == 0x50);
