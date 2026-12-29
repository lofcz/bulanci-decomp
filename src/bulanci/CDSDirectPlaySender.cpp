#include "CDSDirectPlaySender.h"
#include "CDSClassRegistry.h"
#include "CDSApiException.h"
#include "CDSDirectXException.h"

void CDSDirectPlaySender::Bind(IDirectPlay4A* peer, DPID player) {
    connection = peer;
    playerId = player;
}

void CDSDirectPlaySender::Run() {
    bool locked = false;
    for (;;) {
        if (WaitForSingleObject(wakeEvent, INFINITE) == WAIT_FAILED)
            CDSApiException::ThrowLastError();
        if (stopping)
            return;
        if (!connection)
            continue;
        try {
            while (queue.GetUsed()) {
                queue.Lock();
                locked = true;
                uint length;
                queue.Read(&length, sizeof(length));
                queue.Read(scratch.get(), length);
                locked = false;
                queue.Unlock();
                if (connection) {
                    HRESULT result = connection->Send(playerId, DPID_ALLPLAYERS, DPSEND_GUARANTEED,
                                                      scratch.get(), length);
                    if (FAILED(result))
                        CDSDirectXException::ThrowFromHResult(CDSDirectXException::DirectPlay, result);
                }
            }
        } catch (CDSException*) {
            if (locked)
                queue.Unlock();
            throw;
        }
    }
}

CDSDirectPlaySender::CDSDirectPlaySender() {
    wakeEvent = CreateEventW(NULL, FALSE, FALSE, NULL);
    if (!wakeEvent)
        CDSApiException::ThrowLastError();
    scratchCapacity = 0;
    stopping = false;
    queue.Configure(InitialQueueSize, QueueGrowth, true);
    connection = 0;
    playerId = 0;
    Start(false);
}

ClassRegEntry* CDSDirectPlaySender::GetObjectClassTable() {
    return &directPlaySenderClass;
}

CDSDirectPlaySender::~CDSDirectPlaySender() {
    stopping = true;
    SetEvent(wakeEvent);
    while (!HasExited()) {}
    CloseHandle(wakeEvent);
}

void CDSDirectPlaySender::Unbind() {
    connection = 0;
}

void CDSDirectPlaySender::EnsureScratchBuffer(uint length) {
    if (length > scratchCapacity) {
        scratch.allocate(length);
        scratchCapacity = length;
    }
}

void CDSDirectPlaySender::EnqueueSend(const void* data, uint length) {
    queue.Lock();
    EnsureScratchBuffer(length);
    queue.Write(&length, sizeof(length));
    queue.Write(data, length);
    queue.Unlock();
    SetEvent(wakeEvent);
}

void* __cdecl CDSDirectPlaySender::CreateObject() {
    return new CDSDirectPlaySender;
}

ClassRegEntry directPlaySenderClass(CDSDirectPlaySender::ClassId, &objectClass, CDSDirectPlaySender::CreateObject);

CDSInterfaceLink directPlaySenderRunnableLink(&directPlaySenderClass, &runnableInterface,
    CastClassInterface<CDSDirectPlaySender, IDSRunnable>);

CDSObject* CDSDirectPlaySender::GetOwner() {
    return this;
}

void CDSDirectPlaySender::ReleaseObject() {
    delete this;
}
