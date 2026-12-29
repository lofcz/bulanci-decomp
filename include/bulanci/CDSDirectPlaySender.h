#pragma once

#include "CDSMemQueue.h"
#include "CDSHeapBuffer.h"
#include "CDSWorkingThread.h"
#include "DirectPlay.h"

class CDSDirectPlaySender : public CDSObject, public IDSRunnable {
    static CDSInterfaceLink runnableLink;

    enum { InitialQueueSize = 8192, QueueGrowth = 2048 };
    CDSMemQueue queue;
    CDSHeapBuffer scratch;
    uint scratchCapacity;
    HANDLE wakeEvent;
    bool stopping;
    IDirectPlay4A* connection;
    DPID playerId;

    void EnsureScratchBuffer(uint length);
public:
    enum { ClassId = 0x47 };
    static ClassRegEntry classInfo;
    virtual CDSObject* GetOwner();
    virtual void ReleaseObject();
    CDSDirectPlaySender();
    void Unbind();
    void EnqueueSend(const void* data, uint length);
    void Bind(IDirectPlay4A* peer, DPID player);
    virtual void Run();
    virtual ClassRegEntry* GetObjectClassTable();
    virtual ~CDSDirectPlaySender();
    static void* __cdecl CreateObject();
};
STATIC_ASSERT(sizeof(CDSDirectPlaySender) == 0x50);
