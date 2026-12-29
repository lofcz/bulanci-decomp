#include "CDSDirectPlay.h"
#include <ObjBase.h>
#include "CDSClassRegistry.h"
#include "CDSDirectXException.h"
#include <string.h>

static inline void CheckDirectPlayResult(HRESULT result) {
    if (FAILED(result))
        CDSDirectXException::ThrowFromHResult(CDSDirectXException::DirectPlay, result);
}

BOOL CALLBACK CDSDirectPlay::OnSession(const DPSESSIONDESC2* session, DWORD*, DWORD flags, void* context) {
    SessionQuery* query = static_cast<SessionQuery*>(context);
    if ((flags & DPESC_TIMEDOUT) || !query->visit)
        return FALSE;
    query->visit(session, query->context);
    return TRUE;
}

HRESULT CDSDirectPlay::Receive(DPID* from, void* data, DWORD* size) {
    DPID recipient = 0;
    return connection->Receive(from, &recipient, 0, data, size);
}

void CDSDirectPlay::InitializeConnection() {
    CheckDirectPlayResult(connection->InitializeConnection(address.get(), 0));
    initialized = true;
}

HRESULT CDSDirectPlay::EnumSessions(SessionVisitor visit, void* context) {
    SessionQuery query(visit, context);
    DPSESSIONDESC2 filter;
    memset(&filter, 0, sizeof(filter));
    filter.dwSize = sizeof(filter);
    filter.guidApplication = applicationId;
    DWORD flags = DPENUMSESSIONS_AVAILABLE | DPENUMSESSIONS_RETURNSTATUS |
                 (visit ? DPENUMSESSIONS_ASYNC : DPENUMSESSIONS_STOPASYNC);
    return connection->EnumSessions(&filter, 0, OnSession, &query, flags);
}

void CDSDirectPlay::CreateLocalPlayer() {
    CheckDirectPlayResult(connection->CreatePlayer(&localPlayerId, NULL, NULL, NULL, 0, 0));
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

void CDSDirectPlay::Send(DPID, const void* data, DWORD length, DWORD) {
    sender.EnqueueSend(data, length);
}

void CDSDirectPlay::SetGuids(const GUID& provider, const GUID& application) {
    Shutdown();
    providerId = provider;
    applicationId = application;
    HRESULT result = CoCreateInstance(CLSID_DirectPlay, 0, CLSCTX_INPROC_SERVER, IID_IDirectPlay4A,
                                      reinterpret_cast<void**>(&connection));
    CheckDirectPlayResult(result);
    result = CoCreateInstance(CLSID_DirectPlayLobby, 0, CLSCTX_INPROC_SERVER, IID_IDirectPlayLobby3A,
                              reinterpret_cast<void**>(&lobby));
    CheckDirectPlayResult(result);
}

void CDSDirectPlay::HostSession(char* name) {
    CloseSession();
    DPSESSIONDESC2 session;
    memset(&session, 0, sizeof(session));
    session.dwSize = sizeof(session);
    session.guidApplication = applicationId;
    session.dwFlags = DPSESSION_DIRECTPLAYPROTOCOL | DPSESSION_KEEPALIVE | DPSESSION_MIGRATEHOST;
    session.lpszSessionNameA = name;
    CheckDirectPlayResult(connection->Open(&session, DPOPEN_CREATE));
    sessionOpen = true;
    CreateLocalPlayer();
}

void CDSDirectPlay::JoinSession(const GUID& instance) {
    CloseSession();
    DPSESSIONDESC2 session;
    memset(&session, 0, sizeof(session));
    session.dwSize = sizeof(session);
    session.guidApplication = applicationId;
    session.dwFlags = DPSESSION_DIRECTPLAYPROTOCOL;
    session.guidInstance = instance;
    CheckDirectPlayResult(connection->Open(&session, DPOPEN_JOIN));
    sessionOpen = true;
    CreateLocalPlayer();
}

void CDSDirectPlay::ConnectTCP(const GUID& provider, const GUID& application, const char* host, ...) {
    SetGuids(provider, application);
    DPCOMPOUNDADDRESSELEMENT parts[4];
    parts[0].guidDataType = DPAID_ServiceProvider;
    parts[0].dwDataSize = sizeof(GUID);
    parts[0].lpData = &providerId;
    DWORD count = 1;
    if (providerId == DPSPGUID_TCPIP) {
        parts[1].guidDataType = DPAID_INet;
        parts[1].dwDataSize = strlen(host) + 1;
        parts[1].lpData = const_cast<char*>(host);
        count = 2;
    }

    HRESULT result = lobby->CreateCompoundAddress(parts, count, 0, &addressSize);
    if (result != DPERR_BUFFERTOOSMALL)
        CDSDirectXException::ThrowFromHResult(CDSDirectXException::DirectPlay, result);
    address.allocate(addressSize);
    result = lobby->CreateCompoundAddress(parts, count, address.get(), &addressSize);
    CheckDirectPlayResult(result);
    InitializeConnection();
}

BOOL CALLBACK CDSDirectPlay::OnProvider(const GUID* provider, const void* data, DWORD length,
                                        const DPNAME*, DWORD, void* context) {
    CDSDirectPlay* session = static_cast<CDSDirectPlay*>(context);
    if (*provider == session->providerId) {
        session->addressSize = length;
        session->address.allocate(session->addressSize);
        memcpy(session->address.get(), data, length);
        return FALSE;
    }
    return TRUE;
}

void CDSDirectPlay::ConnectLobby(const GUID& provider, const GUID& application) {
    SetGuids(provider, application);
    HRESULT result = connection->EnumConnections(&applicationId, OnProvider, this, DPCONNECTION_DIRECTPLAY);
    CheckDirectPlayResult(result);
    if (!address.get())
        CDSDirectXException::ThrowFromHResult(CDSDirectXException::DirectPlay, E_INVALIDARG);
    InitializeConnection();
}

void* __cdecl CDSDirectPlay::CreateObject() {
    return new CDSDirectPlay;
}

ClassRegEntry directPlayClass(CDSDirectPlay::ClassId, &objectClass, CDSDirectPlay::CreateObject);
