#ifndef _C_D_S_DIRECT_PLAY
#define _C_D_S_DIRECT_PLAY

#include "CDSDirectPlaySender.h"
#include <Guiddef.h>

#define DP_OK ((HRESULT)0)
#define MAKE_DPHRESULT(code) ((HRESULT)(0x88770000L | (code)))
#define DPERR_BUFFERTOOSMALL MAKE_DPHRESULT(30)
#define DPERR_NOMESSAGES MAKE_DPHRESULT(190)
#define DPERR_SESSIONLOST MAKE_DPHRESULT(310)
#define DPERR_CONNECTING MAKE_DPHRESULT(350)

#define DPID_SYSMSG 0
#define DPID_ALLPLAYERS 0
#define DPSEND_GUARANTEED 0x0001
#define DPSYS_DESTROYPLAYERORGROUP 0x0005
#define DPSYS_SESSIONLOST 0x0031
#define DPSYS_HOST 0x0101
#define DPCONNECTION_DIRECTPLAY 0x0001
#define DPESC_TIMEDOUT 0x0001
#define DPENUMSESSIONS_AVAILABLE 0x0001
#define DPENUMSESSIONS_ASYNC 0x0010
#define DPENUMSESSIONS_STOPASYNC 0x0020
#define DPENUMSESSIONS_RETURNSTATUS 0x0080
#define DPSESSION_MIGRATEHOST 0x0004
#define DPSESSION_KEEPALIVE 0x0040
#define DPSESSION_DIRECTPLAYPROTOCOL 0x2000
#define DPOPEN_JOIN 0x0001
#define DPOPEN_CREATE 0x0002

#define CLSCTX_INPROC_SERVER 0x0001
#define E_INVALIDARG ((HRESULT)0x80070057L)

extern "C" {
    extern const GUID DPSPGUID_TCPIP;
    extern const GUID DPSPGUID_IPX;
}

struct DirectPlayObject {
    virtual HRESULT __stdcall QueryInterface(const GUID& type, void** object) = 0;
    virtual ulong __stdcall AddRef() = 0;
    virtual ulong __stdcall Release() = 0;
};

struct DirectPlayConnection : DirectPlayObject {
    typedef BOOL (__stdcall *PlayerCallback)(uint, uint, const void*, uint, void*);
    typedef BOOL (__stdcall *SessionCallback)(const void* session, uint* timeout,
                                              uint flags, void* context);
    typedef BOOL (__stdcall *ProviderCallback)(const GUID* provider, const void* address,
                                               uint length, const void* name, uint flags, void* context);

    virtual HRESULT __stdcall AddPlayerToGroup(uint, uint) = 0;
    virtual HRESULT __stdcall Close() = 0;
    virtual HRESULT __stdcall CreateGroup(uint*, void*, void*, uint, uint) = 0;
    virtual HRESULT __stdcall CreatePlayer(uint* playerId, void* name, HANDLE event,
                                           void* data, uint length, uint flags) = 0;
    virtual HRESULT __stdcall DeletePlayerFromGroup(uint, uint) = 0;
    virtual HRESULT __stdcall DestroyGroup(uint) = 0;
    virtual HRESULT __stdcall DestroyPlayer(uint playerId) = 0;
    virtual HRESULT __stdcall EnumGroupPlayers(uint, GUID*, PlayerCallback, void*, uint) = 0;
    virtual HRESULT __stdcall EnumGroups(GUID*, PlayerCallback, void*, uint) = 0;
    virtual HRESULT __stdcall EnumPlayers(GUID*, PlayerCallback, void*, uint) = 0;
    virtual HRESULT __stdcall EnumSessions(void* filter, uint timeout, SessionCallback callback,
                                           void* context, uint flags) = 0;
    virtual HRESULT __stdcall GetCaps(void*, uint) = 0;
    virtual HRESULT __stdcall GetGroupData(uint, void*, uint*, uint) = 0;
    virtual HRESULT __stdcall GetGroupName(uint, void*, uint*) = 0;
    virtual HRESULT __stdcall GetMessageCount(uint, uint*) = 0;
    virtual HRESULT __stdcall GetPlayerAddress(uint, void*, uint*) = 0;
    virtual HRESULT __stdcall GetPlayerCaps(uint, void*, uint) = 0;
    virtual HRESULT __stdcall GetPlayerData(uint, void*, uint*, uint) = 0;
    virtual HRESULT __stdcall GetPlayerName(uint, void*, uint*) = 0;
    virtual HRESULT __stdcall GetSessionDesc(void*, uint*) = 0;
    virtual HRESULT __stdcall Initialize(GUID*) = 0;
    virtual HRESULT __stdcall Open(void* session, uint flags) = 0;
    virtual HRESULT __stdcall Receive(uint* from, uint* to, uint flags, void* data, uint* length) = 0;
    virtual HRESULT __stdcall Send(uint from, uint to, uint flags, void* data, uint length) = 0;
    virtual HRESULT __stdcall SetGroupData(uint, void*, uint, uint) = 0;
    virtual HRESULT __stdcall SetGroupName(uint, void*, uint) = 0;
    virtual HRESULT __stdcall SetPlayerData(uint, void*, uint, uint) = 0;
    virtual HRESULT __stdcall SetPlayerName(uint, void*, uint) = 0;
    virtual HRESULT __stdcall SetSessionDesc(void*, uint) = 0;
    virtual HRESULT __stdcall AddGroupToGroup(uint, uint) = 0;
    virtual HRESULT __stdcall CreateGroupInGroup(uint, uint*, void*, void*, uint, uint) = 0;
    virtual HRESULT __stdcall DeleteGroupFromGroup(uint, uint) = 0;
    virtual HRESULT __stdcall EnumConnections(const GUID* application, ProviderCallback callback,
                                              void* context, uint flags) = 0;
    virtual HRESULT __stdcall EnumGroupsInGroup(uint, GUID*, PlayerCallback, void*, uint) = 0;
    virtual HRESULT __stdcall GetGroupConnectionSettings(uint, uint, void*, uint*) = 0;
    virtual HRESULT __stdcall InitializeConnection(void* address, uint flags) = 0;
};

struct DirectPlayLobby : DirectPlayObject {
    struct AddressPart {
        GUID type;
        uint size;
        const void* data;
    };
    typedef BOOL (__stdcall *AddressCallback)(const GUID&, uint, const void*, void*);
    typedef BOOL (__stdcall *AddressTypeCallback)(const GUID&, void*, uint);
    typedef BOOL (__stdcall *ApplicationCallback)(const void*, void*, uint);

    virtual HRESULT __stdcall Connect(uint, void**, DirectPlayObject*) = 0;
    virtual HRESULT __stdcall CreateAddress(const GUID&, const GUID&, const void*, uint, void*, uint*) = 0;
    virtual HRESULT __stdcall EnumAddress(AddressCallback, const void*, uint, void*) = 0;
    virtual HRESULT __stdcall EnumAddressTypes(AddressTypeCallback, const GUID&, void*, uint) = 0;
    virtual HRESULT __stdcall EnumLocalApplications(ApplicationCallback, void*, uint) = 0;
    virtual HRESULT __stdcall GetConnectionSettings(uint, void*, uint*) = 0;
    virtual HRESULT __stdcall ReceiveLobbyMessage(uint, uint, uint*, void*, uint*) = 0;
    virtual HRESULT __stdcall RunApplication(uint, uint*, void*, HANDLE) = 0;
    virtual HRESULT __stdcall SendLobbyMessage(uint, uint, void*, uint) = 0;
    virtual HRESULT __stdcall SetConnectionSettings(uint, uint, void*) = 0;
    virtual HRESULT __stdcall SetLobbyMessageEvent(uint, uint, HANDLE) = 0;
    virtual HRESULT __stdcall CreateCompoundAddress(const AddressPart* parts, uint count,
                                                    void* address, uint* size) = 0;
};

class CDSDirectPlay : public CDSObject {
public:
    virtual CDSObject* GetOwner() { return this; }
    typedef GUID Guid;
    STATIC_ASSERT(sizeof(Guid) == 16);
    struct Session {
        uint size, flags;
        Guid instance, application;
        uint maxPlayers, currentPlayers;
        const char* name;
        const char* password;
        uint reserved[2];
        uint userData[4];
    };
    STATIC_ASSERT(sizeof(Session) == 0x50);
    typedef void (__cdecl *SessionVisitor)(const Session*, void*);
private:
    struct SessionQuery {
        SessionQuery(SessionVisitor visitor, void* data) : visit(visitor), context(data) {}
        SessionVisitor visit;
        void* context;
    };
	// !DECL 0x0043ab40 BEGIN
	/* 43AB40 */ static BOOL __stdcall OnSession(const void* session, uint* timeout,
                                                uint flags, void* context);
	// !DECL 0x0043ab40 END
	// !DECL 0x0043b4c0 BEGIN
	/* 43B4C0 */ static BOOL __stdcall OnProvider(const GUID* provider, const void* data,
                                                 uint length, const void* name, uint flags, void* context);
	// !DECL 0x0043b4c0 END
    DirectPlayConnection* connection;
    DirectPlayLobby* lobby;
    Guid providerId;
    Guid applicationId;
    CDSHeapBuffer address;
    uint addressSize;
    bool sessionOpen;
    bool initialized;
    uint localPlayerId;
    CDSDirectPlaySender sender;
public:
    uint LocalPlayerId() const { return localPlayerId; }
	// !DECL 0x0043ae70 BEGIN
	/* 43AE70 */ void SetGuids(const Guid& provider, const Guid& application);
	// !DECL 0x0043ae70 END
	// !DECL 0x0043af00 BEGIN
	/* 43AF00 */ void HostSession(const char* name);
	// !DECL 0x0043af00 END
	// !DECL 0x0043afa0 BEGIN
	/* 43AFA0 */ void JoinSession(const Guid& instance);
	// !DECL 0x0043afa0 END
	// !DECL 0x0043b360 BEGIN
    // 0x4150ee passes a trailing null after the address and pops all five words.
    /* 43B360 */ void ConnectTCP(const Guid& provider, const Guid& application, const char* host, ...);
	// !DECL 0x0043b360 END
	// !DECL 0x0043b620 BEGIN
	/* 43B620 */ void ConnectLobby(const Guid& provider, const Guid& application);
	// !DECL 0x0043b620 END
	// !DECL 0x0043aae0 BEGIN
	/* 43AAE0 */ void ResetMembers();
	// !DECL 0x0043aae0 END
	// !DECL 0x0043ace0 BEGIN
	/* 43ACE0 */ void CloseSession();
	// !DECL 0x0043ace0 END
	// !DECL 0x0043ae20 BEGIN
	/* 43AE20 */ void Shutdown();
	// !DECL 0x0043ae20 END
	// !DECL 0x0043b6d0 BEGIN
	/* 43B6D0 */ void Send(uint recipient, const void* data, uint length, uint flags);
	// !DECL 0x0043b6d0 END
	// !DECL 0x0043ab70 BEGIN
	/* 43AB70 */ HRESULT Receive(uint* from, void* data, uint* size);
	// !DECL 0x0043ab70 END
	// !DECL 0x0043abd0 BEGIN
	/* 43ABD0 */ void InitializeConnection();
	// !DECL 0x0043abd0 END
	// !DECL 0x0043ac00 BEGIN
	/* 43AC00 */ HRESULT EnumSessions(SessionVisitor visit, void* context);
	// !DECL 0x0043ac00 END
	// !DECL 0x0043aca0 BEGIN
	/* 43ACA0 */ void CreateLocalPlayer();
	// !DECL 0x0043aca0 END
	// !DECL 0x0043b270 BEGIN
	/* 43B270 */ CDSDirectPlay();
	// !DECL 0x0043b270 END
	// !DECL 0x0043b2d0 BEGIN
	/* 43B2D0 */ virtual ClassRegEntry* GetObjectClassTable();
	// !DECL 0x0043b2d0 END
	// !DECL 0x0043b2e0 BEGIN
	/* 43B2E0 */ virtual ~CDSDirectPlay();
	// !DECL 0x0043b2e0 END
	// !DECL 0x0043b600 BEGIN
    // Generated by VC8 for the virtual destructor.
	// !DECL 0x0043b600 END
	// !DECL 0x0043b590 BEGIN
	/* 43B590 */ static void* __cdecl CreateObject();
	// !DECL 0x0043b590 END
};
STATIC_ASSERT(sizeof(CDSDirectPlay) == 0x8c);

#endif
