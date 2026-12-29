#ifndef _C_D_S_DIRECT_PLAY
#define _C_D_S_DIRECT_PLAY

#include "CDSDirectPlaySender.h"
#include <Guiddef.h>

// Only the interface entries used by the session manager are named here.
struct DirectPlayConnection {
    typedef BOOL (__stdcall *SessionCallback)(const void* session, uint* timeout,
                                              uint flags, void* context);
    typedef BOOL (__stdcall *ProviderCallback)(const GUID* provider, const void* address,
                                               uint length, const void* name, uint flags, void* context);
    struct Methods {
        const void* unknown00[2];
        ulong (__stdcall *release)(DirectPlayConnection*);
        const void* addPlayerToGroup;
        HRESULT (__stdcall *close)(DirectPlayConnection*);
        const void* createGroup;
        HRESULT (__stdcall *createPlayer)(DirectPlayConnection*, uint* playerId, void* name,
                                         HANDLE event, void* data, uint length, uint flags);
        const void* unknown1C[2];
        HRESULT (__stdcall *destroyPlayer)(DirectPlayConnection*, uint playerId);
        const void* unknown28[3];
        HRESULT (__stdcall *enumSessions)(DirectPlayConnection*, const void* filter, uint timeout,
                                          SessionCallback callback, void* context, uint flags);
        const void* unknown38[10];
        HRESULT (__stdcall *open)(DirectPlayConnection*, void* session, uint flags);
        HRESULT (__stdcall *receive)(DirectPlayConnection*, uint* from, uint* to, uint flags,
                                    void* data, uint* length);
        HRESULT (__stdcall *send)(DirectPlayConnection*, uint from, uint to, uint flags,
                                  const void* data, uint length);
        const void* unknown6C[8];
        HRESULT (__stdcall *enumConnections)(DirectPlayConnection*, const GUID* application,
                                             ProviderCallback callback, void* context, uint flags);
        const void* unknown90[2];
        HRESULT (__stdcall *initializeConnection)(DirectPlayConnection*, void* address, uint flags);
    };
    const Methods* methods;
};

struct DirectPlayLobby {
    struct AddressPart {
        GUID type;
        uint size;
        const void* data;
    };
    struct Methods {
        const void* unknown00[2];
        ulong (__stdcall *release)(DirectPlayLobby*);
        const void* unknown0C[11];
        HRESULT (__stdcall *createCompoundAddress)(DirectPlayLobby*, const AddressPart* parts,
                                                    uint count, void* address, uint* size);
    };
    const Methods* methods;
};

class CDSDirectPlay : public CDSObject::VirtualBase {
public:
    typedef GUID Guid;
    STATIC_ASSERT(sizeof(Guid) == 16);
    struct Session {
        enum { Join = 1, Create = 2 };
        enum { MigrateHost = 4, KeepAlive = 0x40, Protocol = 0x2000 };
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
	/* 43B2D0 */ virtual char** GetObjectClassTable();
	// !DECL 0x0043b2d0 END
	// !DECL 0x0043b2e0 BEGIN
	/* 43B2E0 */ virtual ~CDSDirectPlay();
	// !DECL 0x0043b2e0 END
    virtual void ReleaseObject();
	// !DECL 0x0043b600 BEGIN
    // Generated by VC8 for the virtual destructor.
	// !DECL 0x0043b600 END
	// !DECL 0x0043b590 BEGIN
	/* 43B590 */ static void* __cdecl CreateObject();
	// !DECL 0x0043b590 END
};
STATIC_ASSERT(sizeof(CDSDirectPlay) == 0x8c);

#endif
