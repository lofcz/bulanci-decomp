#include "CDSDirectPlay.h"
#include "CDSClassRegistry.h"
#include "CDSDirectXException.h"
#include "_Globals.h"
#include <string.h>

extern "C" {
    extern const GUID GUID_NULL;
    extern const GUID DPAID_INet;
    extern const GUID DPAID_ServiceProvider;
    extern const CLSID CLSID_DirectPlayLobby;
    extern const IID IID_IDirectPlayLobby3A;
    extern const CLSID CLSID_DirectPlay;
    extern const IID IID_IDirectPlay4A;
}

extern "C" __declspec(dllimport) HRESULT __stdcall CoCreateInstance(
    const void* classId, void* outer, uint context, const void* interfaceId, void** result);

BOOL __stdcall CDSDirectPlay::OnSession(const void* session, uint* timeout, uint flags, void* context) {
    SessionQuery* query = static_cast<SessionQuery*>(context);
    if ((flags & DPESC_TIMEDOUT) || !query->visit)
        return FALSE;
    query->visit(static_cast<const Session*>(session), query->context);
    return TRUE;
}

HRESULT CDSDirectPlay::Receive(uint* from, void* data, uint* size) {
    uint recipient = 0;
    return connection->Receive(from, &recipient, 0, data, size);
}

void CDSDirectPlay::InitializeConnection() {
    void* compoundAddress = address.get();
    HRESULT result = connection->InitializeConnection(compoundAddress, 0);
    if (FAILED(result))
        CDSDirectXException::CDSDirectXException_ThrowFromHresult(CDSDirectXException::DirectPlay, result);
    initialized = true;
}

HRESULT CDSDirectPlay::EnumSessions(SessionVisitor visit, void* context) {
    SessionQuery query(visit, context);
    Session filter;
    memset(&filter, 0, sizeof(filter));
    filter.size = sizeof(filter);
    filter.application = applicationId;
    uint flags = DPENUMSESSIONS_AVAILABLE | DPENUMSESSIONS_RETURNSTATUS |
                 (visit ? DPENUMSESSIONS_ASYNC : DPENUMSESSIONS_STOPASYNC);
    return connection->EnumSessions(&filter, 0, OnSession, &query, flags);
}

void CDSDirectPlay::CreateLocalPlayer() {
    HRESULT result = connection->CreatePlayer(&localPlayerId, 0, 0, 0, 0, 0);
    if (FAILED(result))
        CDSDirectXException::CDSDirectXException_ThrowFromHresult(CDSDirectXException::DirectPlay, result);
    sender.Bind(connection, localPlayerId);
}

CDSDirectPlay::CDSDirectPlay() {
    ResetMembers();
}

ClassRegEntry* CDSDirectPlay::GetObjectClassTable() {
    return &directPlayClass;
}

CDSDirectPlay::~CDSDirectPlay() {
    Shutdown();
}

void CDSDirectPlay::ResetMembers() {
    lobby = 0;
    connection = 0;
    applicationId = GUID_NULL;
    providerId = GUID_NULL;
    addressSize = 0;
    initialized = false;
    sessionOpen = false;
    localPlayerId = 0;
}

void CDSDirectPlay::CloseSession() {
    if (sessionOpen) {
        if (localPlayerId) {
            sender.Unbind();
            connection->DestroyPlayer(localPlayerId);
            localPlayerId = 0;
        }
        connection->Close();
        sessionOpen = false;
    }
}

void CDSDirectPlay::Shutdown() {
    CloseSession();
    if (lobby)
        lobby->Release();
    if (connection)
        connection->Release();
    address.clear();
    ResetMembers();
}

void CDSDirectPlay::Send(uint recipient, const void* data, uint length, uint flags) {
    sender.EnqueueSend(data, length);
}

void CDSDirectPlay::SetGuids(const Guid& provider, const Guid& application) {
    Shutdown();
    providerId = provider;
    applicationId = application;
    HRESULT result = CoCreateInstance(&CLSID_DirectPlay, 0, CLSCTX_INPROC_SERVER, &IID_IDirectPlay4A,
                                      reinterpret_cast<void**>(&connection));
    if (FAILED(result))
        CDSDirectXException::CDSDirectXException_ThrowFromHresult(CDSDirectXException::DirectPlay, result);
    result = CoCreateInstance(&CLSID_DirectPlayLobby, 0, CLSCTX_INPROC_SERVER, &IID_IDirectPlayLobby3A,
                              reinterpret_cast<void**>(&lobby));
    if (FAILED(result))
        CDSDirectXException::CDSDirectXException_ThrowFromHresult(CDSDirectXException::DirectPlay, result);
}

void CDSDirectPlay::HostSession(const char* name) {
    CloseSession();
    Session session;
    memset(&session, 0, sizeof(session));
    session.size = sizeof(session);
    session.application = applicationId;
    session.flags = DPSESSION_DIRECTPLAYPROTOCOL | DPSESSION_KEEPALIVE | DPSESSION_MIGRATEHOST;
    session.name = name;
    HRESULT result = connection->Open(&session, DPOPEN_CREATE);
    if (FAILED(result))
        CDSDirectXException::CDSDirectXException_ThrowFromHresult(CDSDirectXException::DirectPlay, result);
    sessionOpen = true;
    CreateLocalPlayer();
}

void CDSDirectPlay::JoinSession(const Guid& instance) {
    CloseSession();
    Session session;
    memset(&session, 0, sizeof(session));
    session.size = sizeof(session);
    session.application = applicationId;
    session.flags = DPSESSION_DIRECTPLAYPROTOCOL;
    session.instance = instance;
    HRESULT result = connection->Open(&session, DPOPEN_JOIN);
    if (FAILED(result))
        CDSDirectXException::CDSDirectXException_ThrowFromHresult(CDSDirectXException::DirectPlay, result);
    sessionOpen = true;
    CreateLocalPlayer();
}

void CDSDirectPlay::ConnectTCP(const Guid& provider, const Guid& application, const char* host, ...) {
    SetGuids(provider, application);
    DirectPlayLobby::AddressPart parts[4];
    parts[0].type = DPAID_ServiceProvider;
    parts[0].size = sizeof(Guid);
    parts[0].data = &providerId;
    uint count = 1;
    if (providerId == DPSPGUID_TCPIP) {
        parts[1].type = DPAID_INet;
        parts[1].size = strlen(host) + 1;
        parts[1].data = host;
        count = 2;
    }

    HRESULT result = lobby->CreateCompoundAddress(parts, count, 0, &addressSize);
    if (result != DPERR_BUFFERTOOSMALL)
        CDSDirectXException::CDSDirectXException_ThrowFromHresult(CDSDirectXException::DirectPlay, result);
    address.allocate(addressSize);
    result = lobby->CreateCompoundAddress(parts, count, address.get(), &addressSize);
    if (FAILED(result))
        CDSDirectXException::CDSDirectXException_ThrowFromHresult(CDSDirectXException::DirectPlay, result);
    InitializeConnection();
}

BOOL __stdcall CDSDirectPlay::OnProvider(const GUID* provider, const void* data,
                                        uint length, const void* name, uint flags, void* context) {
    CDSDirectPlay* session = static_cast<CDSDirectPlay*>(context);
    if (*provider == session->providerId) {
        session->addressSize = length;
        session->address.allocate(session->addressSize);
        memcpy(session->address.get(), data, length);
        return FALSE;
    }
    return TRUE;
}

void CDSDirectPlay::ConnectLobby(const Guid& provider, const Guid& application) {
    SetGuids(provider, application);
    HRESULT result = connection->EnumConnections(&applicationId, OnProvider, this, DPCONNECTION_DIRECTPLAY);
    if (FAILED(result))
        CDSDirectXException::CDSDirectXException_ThrowFromHresult(CDSDirectXException::DirectPlay, result);
    if (!address.get())
        CDSDirectXException::CDSDirectXException_ThrowFromHresult(CDSDirectXException::DirectPlay, E_INVALIDARG);
    InitializeConnection();
}

void* __cdecl CDSDirectPlay::CreateObject() {
    return new CDSDirectPlay;
}

ClassRegEntry directPlayClass(0x38, &objectClass, CDSDirectPlay::CreateObject);
