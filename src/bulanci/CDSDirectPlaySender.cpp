#include "CDSDirectPlaySender.h"
#include "CDSClassRegistry.h"
#include "CDSApiException.h"
#include "CDSDirectPlay.h"
#include "CDSDirectXException.h"
extern "C" {
    __declspec(dllimport) HANDLE __stdcall CreateEventW(void*, BOOL, BOOL, const wchar_t*);
    __declspec(dllimport) DWORD __stdcall WaitForSingleObject(HANDLE handle, DWORD timeout);
    __declspec(dllimport) BOOL __stdcall SetEvent(HANDLE event);
    __declspec(dllimport) BOOL __stdcall CloseHandle(HANDLE handle);
}

void CDSDirectPlaySender::Bind(DirectPlayConnection* peer, uint player) {
    connection = peer;
    playerId = player;
}

void CDSDirectPlaySender::Run() {
    bool locked = false;
    for (;;) {
        if (WaitForSingleObject(wakeEvent, INFINITE) == WAIT_FAILED)
            CDSApiException::CDSApiException_ThrowFromGetLastError();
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
                        CDSDirectXException::CDSDirectXException_ThrowFromHresult(CDSDirectXException::DirectPlay, result);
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
    wakeEvent = CreateEventW(0, FALSE, FALSE, 0);
    if (!wakeEvent)
        CDSApiException::CDSApiException_ThrowFromGetLastError();
    scratchCapacity = 0;
    stopping = false;
    queue.Configure(8192, 2048, true);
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

ClassRegEntry directPlaySenderClass(0x47, &objectClass, CDSDirectPlaySender::CreateObject);

CDSInterfaceLink directPlaySenderRunnableLink(&directPlaySenderClass, &runnableInterface,
    CastClassInterface<CDSDirectPlaySender, IDSRunnable>);

CDSObject* CDSDirectPlaySender::GetOwner() {
    return this;
}

void CDSDirectPlaySender::ReleaseObject() {
    delete this;
}
