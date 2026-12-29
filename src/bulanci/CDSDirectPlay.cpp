#include "CDSDirectPlay.h"

// !PROLOGUE BEGIN
#include "CDSDirectXException.h"
#include "_Globals.h"

template <class Interface>
static inline void ReleaseInterface(Interface*& peer) {
    if (peer)
        peer->methods->release(peer);
}
// !PROLOGUE END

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
HRESULT CDSDirectPlay::EnumSessions(void* callback, void* context) { STUB_BODY(); return 0; }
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

