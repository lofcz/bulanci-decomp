#ifndef _C_D_S_DIRECT_PLAY
#define _C_D_S_DIRECT_PLAY

#include "CDSDirectPlaySender.h"

// Only the interface entries used by the session manager are named here.
struct DirectPlayConnection {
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
        const void* unknown28[14];
        HRESULT (__stdcall *open)(DirectPlayConnection*, void* session, uint flags);
        HRESULT (__stdcall *receive)(DirectPlayConnection*, uint* from, uint* to, uint flags,
                                    void* data, uint* length);
        const void* unknown68[12];
        HRESULT (__stdcall *initializeConnection)(DirectPlayConnection*, void* address, uint flags);
    };
    const Methods* methods;
};

struct DirectPlayLobby {
    struct Methods {
        const void* unknown00[2];
        ulong (__stdcall *release)(DirectPlayLobby*);
    };
    const Methods* methods;
};

class CDSDirectPlay : public CDSObject {
    struct Guid {
        uint words[4];
    };
    DirectPlayConnection* connection;
    DirectPlayLobby* lobby;
    Guid providerId;
    Guid applicationId;
    void* address;
    uint addressSize;
    bool sessionOpen;
    bool initialized;
    uint localPlayerId;
    CDSDirectPlaySender sender;
public:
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
	/* 43AC00 */ HRESULT EnumSessions(void* callback, void* context);
	// !DECL 0x0043ac00 END
	// !DECL 0x0043aca0 BEGIN
	/* 43ACA0 */ void CreateLocalPlayer();
	// !DECL 0x0043aca0 END
	// !DECL 0x0043b270 BEGIN
	/* 43B270 */ uchar CDSDirectPlay_ctor(uchar param_1);
	// !DECL 0x0043b270 END
	// !DECL 0x0043b2d0 BEGIN
	/* 43B2D0 */ uchar* CDSDirectPlay_GetClassTable();
	// !DECL 0x0043b2d0 END
	// !DECL 0x0043b2e0 BEGIN
	/* 43B2E0 */ void CDSDirectPlay_dtor_body(uchar param_1);
	// !DECL 0x0043b2e0 END
	// !DECL 0x0043b600 BEGIN
	/* 43B600 */ void* CDSDirectPlay_scalar_deleting_dtor(uchar param_1);
	// !DECL 0x0043b600 END
};
STATIC_ASSERT(sizeof(CDSDirectPlay) == 0x8c);

#endif
