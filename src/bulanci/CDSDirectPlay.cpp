#include "CDSDirectPlay.h"

// !PROLOGUE BEGIN
#include "CDSDirectXException.h"
#include "_Globals.h"
#include <string.h>

extern "C" __declspec(dllimport) HRESULT __stdcall CoCreateInstance(
    const void* classId, void* outer, uint context, const void* interfaceId, void** result);

template <class Interface>
static inline void ReleaseInterface(Interface*& peer) {
    if (peer)
        peer->methods->release(peer);
}

static inline void AllocateAddress(void*& address, uint length) {
    _Globals* allocator = reinterpret_cast<_Globals*>(&DAT_004b7c94);
    if (address)
        allocator->Runtime_Free(address);
    address = 0;
    address = allocator->Runtime_MallocOrThrow(length);
}
// !PROLOGUE END

// !FUNC 0x0043ab40 BEGIN
/* 43AB40-43AB6C 0002C */
BOOL __stdcall CDSDirectPlay::OnSession(const void* session, uint* timeout, uint flags, void* context) {
    SessionQuery* query = static_cast<SessionQuery*>(context);
    if ((flags & 1) || !query->visit)
        return FALSE;
    query->visit(static_cast<const Session*>(session), query->context);
    return TRUE;
}
// !FUNC 0x0043ab40 END

// !FUNC 0x0043ab70 BEGIN
/* 43AB70-43AB9E 0002E */
HRESULT CDSDirectPlay::Receive(uint* from, void* data, uint* size) {
    uint recipient = 0;
    return connection->methods->receive(connection, from, &recipient, 0, data, size);
}
// !FUNC 0x0043ab70 END

// !FUNC 0x0043abd0 BEGIN
/* 43ABD0-43ABFC 0002C */
void CDSDirectPlay::InitializeConnection() {
    void* compoundAddress = address;
    HRESULT result = connection->methods->initializeConnection(connection, compoundAddress, 0);
    if (result < 0)
        CDSDirectXException::CDSDirectXException_ThrowFromHresult(2, result);
    initialized = true;
}
// !FUNC 0x0043abd0 END

// !FUNC 0x0043ac00 BEGIN
/* 43AC00-43AC97 00097 */
HRESULT CDSDirectPlay::EnumSessions(SessionVisitor visit, void* context) {
    SessionQuery query;
    query.visit = visit;
    query.context = context;
    Session filter;
    memset(&filter, 0, sizeof(filter));
    filter.size = sizeof(filter);
    filter.application = applicationId;
    enum { Available = 1, Async = 0x10, StopAsync = 0x20, ReturnStatus = 0x80 };
    uint flags = Available | ReturnStatus | (visit ? Async : StopAsync);
    return connection->methods->enumSessions(connection, &filter, 0, OnSession, &query, flags);
}
// !FUNC 0x0043ac00 END

// !FUNC 0x0043aca0 BEGIN
/* 43ACA0-43ACDE 0003E */
void CDSDirectPlay::CreateLocalPlayer() {
    HRESULT result = connection->methods->createPlayer(connection, &localPlayerId, 0, 0, 0, 0, 0);
    if (result < 0)
        CDSDirectXException::CDSDirectXException_ThrowFromHresult(2, result);
    sender.Bind(connection, localPlayerId);
}
// !FUNC 0x0043aca0 END

// !FUNC 0x0043b270 BEGIN
/* 43B270-43B2CE 0005E */
uchar CDSDirectPlay::CDSDirectPlay_ctor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0043b270 END

// !FUNC 0x0043b2d0 BEGIN
/* 43B2D0-43B2D6 00006 */
uchar* CDSDirectPlay::CDSDirectPlay_GetClassTable() {
    return reinterpret_cast<uchar*>(&DAT_004b83c8);
}
// !FUNC 0x0043b2d0 END

// !FUNC 0x0043b2e0 BEGIN
/* 43B2E0-43B356 00076 */
void CDSDirectPlay::CDSDirectPlay_dtor_body(uchar param_1) { STUB_BODY(); }
// !FUNC 0x0043b2e0 END

// !FUNC 0x0043b600 BEGIN
/* 43B600-43B61E 0001E */
void* CDSDirectPlay::CDSDirectPlay_scalar_deleting_dtor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0043b600 END

// !FUNC 0x0043aae0 BEGIN
/* 43AAE0-43AB3D 0005D */
void CDSDirectPlay::ResetMembers() {
    lobby = 0;
    connection = 0;
    const Guid& empty = *reinterpret_cast<const Guid*>(&DAT_0049efd8);
    applicationId = empty;
    providerId = empty;
    addressSize = 0;
    initialized = false;
    sessionOpen = false;
    localPlayerId = 0;
}
// !FUNC 0x0043aae0 END

// !FUNC 0x0043ace0 BEGIN
/* 43ACE0-43AD1E 0003E */
void CDSDirectPlay::CloseSession() {
    if (sessionOpen) {
        if (localPlayerId) {
            sender.Unbind();
            connection->methods->destroyPlayer(connection, localPlayerId);
            localPlayerId = 0;
        }
        connection->methods->close(connection);
        sessionOpen = false;
    }
}
// !FUNC 0x0043ace0 END

// !FUNC 0x0043ae20 BEGIN
/* 43AE20-43AE6B 0004B */
void CDSDirectPlay::Shutdown() {
    CloseSession();
    ReleaseInterface(lobby);
    ReleaseInterface(connection);
    if (address)
        reinterpret_cast<_Globals*>(&DAT_004b7c94)->Runtime_Free(address);
    address = 0;
    ResetMembers();
}
// !FUNC 0x0043ae20 END

// !FUNC 0x0043b6d0 BEGIN
/* 43B6D0-43B6E5 00015 */
void CDSDirectPlay::Send(uint recipient, const void* data, uint length, uint flags) {
    sender.EnqueueSend(data, length);
}
// !FUNC 0x0043b6d0 END

// !FUNC 0x0043ae70 BEGIN
/* 43AE70-43AF00 00090 */
void CDSDirectPlay::SetGuids(const Guid& provider, const Guid& application) {
    Shutdown();
    providerId = provider;
    applicationId = application;
    HRESULT result = CoCreateInstance(&DAT_00486d50, 0, 1, &DAT_00486d60,
                                      reinterpret_cast<void**>(&connection));
    if (result < 0)
        CDSDirectXException::CDSDirectXException_ThrowFromHresult(2, result);
    result = CoCreateInstance(&DAT_00486d10, 0, 1, &DAT_00486d20,
                              reinterpret_cast<void**>(&lobby));
    if (result < 0)
        CDSDirectXException::CDSDirectXException_ThrowFromHresult(2, result);
}
// !FUNC 0x0043ae70 END

// !FUNC 0x0043af00 BEGIN
/* 43AF00-43AF9B 0009B */
void CDSDirectPlay::HostSession(const char* name) {
    CloseSession();
    Session session;
    memset(&session, 0, sizeof(session));
    session.size = sizeof(session);
    session.application = applicationId;
    session.flags = Session::Protocol | Session::KeepAlive | Session::MigrateHost;
    session.name = name;
    HRESULT result = connection->methods->open(connection, &session, Session::Create);
    if (result < 0)
        CDSDirectXException::CDSDirectXException_ThrowFromHresult(2, result);
    sessionOpen = true;
    CreateLocalPlayer();
}
// !FUNC 0x0043af00 END

// !FUNC 0x0043afa0 BEGIN
/* 43AFA0-43B052 000B2 */
void CDSDirectPlay::JoinSession(const Guid& instance) {
    CloseSession();
    Session session;
    memset(&session, 0, sizeof(session));
    session.size = sizeof(session);
    session.application = applicationId;
    session.flags = Session::Protocol;
    session.instance = instance;
    HRESULT result = connection->methods->open(connection, &session, Session::Join);
    if (result < 0)
        CDSDirectXException::CDSDirectXException_ThrowFromHresult(2, result);
    sessionOpen = true;
    CreateLocalPlayer();
}
// !FUNC 0x0043afa0 END

// !FUNC 0x0043b360 BEGIN
/* 43B360-43B4B1 00151 */
void CDSDirectPlay::ConnectTCP(CDSDirectPlay* session, const Guid& provider,
                               const Guid& application, const char* host) {
    session->SetGuids(provider, application);
    DirectPlayLobby::AddressPart parts[4];
    parts[0].type = *reinterpret_cast<const Guid*>(&DAT_00486d00);
    parts[0].size = sizeof(Guid);
    parts[0].data = &session->providerId;
    uint count = 1;
    if (session->providerId == *reinterpret_cast<const Guid*>(&DAT_00486d30)) {
        parts[1].type = *reinterpret_cast<const Guid*>(&DAT_00486cf0);
        parts[1].size = strlen(host) + 1;
        parts[1].data = host;
        count = 2;
    }

    HRESULT result = session->lobby->methods->createCompoundAddress(
        session->lobby, parts, count, 0, &session->addressSize);
    const HRESULT bufferTooSmall = 0x8877001e;
    if (result != bufferTooSmall)
        CDSDirectXException::CDSDirectXException_ThrowFromHresult(2, result);
    AllocateAddress(session->address, session->addressSize);
    result = session->lobby->methods->createCompoundAddress(
        session->lobby, parts, count, session->address, &session->addressSize);
    if (result < 0)
        CDSDirectXException::CDSDirectXException_ThrowFromHresult(2, result);
    session->InitializeConnection();
}
// !FUNC 0x0043b360 END

// !FUNC 0x0043b4c0 BEGIN
/* 43B4C0-43B528 00068 */
BOOL __stdcall CDSDirectPlay::OnProvider(const GUID* provider, const void* data,
                                        uint length, const void* name, uint flags, void* context) {
    CDSDirectPlay* session = static_cast<CDSDirectPlay*>(context);
    if (*provider == session->providerId) {
        session->addressSize = length;
        AllocateAddress(session->address, session->addressSize);
        memcpy(session->address, data, length);
        return FALSE;
    }
    return TRUE;
}
// !FUNC 0x0043b4c0 END

// !FUNC 0x0043b620 BEGIN
/* 43B620-43B67D 0005D */
void CDSDirectPlay::ConnectLobby(const Guid& provider, const Guid& application) {
    SetGuids(provider, application);
    HRESULT result = connection->methods->enumConnections(connection, &applicationId, OnProvider, this, 1);
    if (result < 0)
        CDSDirectXException::CDSDirectXException_ThrowFromHresult(2, result);
    if (!address)
        CDSDirectXException::CDSDirectXException_ThrowFromHresult(2, 0x80070057);
    InitializeConnection();
}
// !FUNC 0x0043b620 END

