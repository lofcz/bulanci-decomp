#pragma once

#include "CDSDirectPlaySender.h"

class CDSDirectPlay : public CDSObject {
public:
    enum { ClassId = 0x38 };
    static ClassRegEntry classInfo;
    typedef void (__cdecl *SessionVisitor)(const DPSESSIONDESC2*, void*);

private:
    struct SessionQuery {
        SessionQuery(SessionVisitor visitor, void* data) : visit(visitor), context(data) {}
        SessionVisitor visit;
        void* context;
    };

    IDirectPlay4A* connection;
    IDirectPlayLobby3A* lobby;
    GUID providerId;
    GUID applicationId;
    CDSHeapBuffer address;
    DWORD addressSize;
    bool sessionOpen;
    bool initialized;
    DPID localPlayerId;
    CDSDirectPlaySender sender;

    static BOOL CALLBACK OnSession(const DPSESSIONDESC2* session, DWORD* timeout, DWORD flags, void* context);
    static BOOL CALLBACK OnProvider(const GUID* provider, const void* data, DWORD length,
                                    const DPNAME* name, DWORD flags, void* context);
    void ResetMembers();
    void SetGuids(const GUID& provider, const GUID& application);
    void InitializeConnection();
    void CreateLocalPlayer();

public:
    CDSDirectPlay();
    virtual ~CDSDirectPlay();
    virtual CDSObject* GetOwner() { return this; }
    virtual ClassRegEntry* GetObjectClassTable();
    static void* __cdecl CreateObject();

    DPID LocalPlayerId() const { return localPlayerId; }
    void ConnectTCP(const GUID& provider, const GUID& application, const char* host, ...);
    void ConnectLobby(const GUID& provider, const GUID& application);
    HRESULT EnumSessions(SessionVisitor visit, void* context);
    void HostSession(char* name);
    void JoinSession(const GUID& instance);
    void CloseSession();
    void Shutdown();
    void Send(DPID recipient, const void* data, DWORD length, DWORD flags);
    HRESULT Receive(DPID* from, void* data, DWORD* size);

    template<class Message>
    void Broadcast(const Message& message) {
        Send(DPID_ALLPLAYERS, &message, sizeof(message), DPSEND_GUARANTEED);
    }
};
STATIC_ASSERT(sizeof(CDSDirectPlay) == 0x8c);
