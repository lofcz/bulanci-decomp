#pragma once

#include "DirectPlayErrors.h"
#include <Unknwn.h>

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

extern "C" {
    extern const GUID DPSPGUID_TCPIP;
    extern const GUID DPSPGUID_IPX;
    extern const GUID DPAID_INet;
    extern const GUID DPAID_ServiceProvider;
    extern const CLSID CLSID_DirectPlayLobby;
    extern const IID IID_IDirectPlayLobby3A;
    extern const CLSID CLSID_DirectPlay;
    extern const IID IID_IDirectPlay4A;
}

typedef DWORD DPID;

struct DPNAME {
    DWORD dwSize, dwFlags;
    union { LPWSTR lpszShortName; LPSTR lpszShortNameA; };
    union { LPWSTR lpszLongName; LPSTR lpszLongNameA; };
};

struct DPSESSIONDESC2 {
    DWORD dwSize, dwFlags;
    GUID guidInstance, guidApplication;
    DWORD dwMaxPlayers, dwCurrentPlayers;
    union { LPWSTR lpszSessionName; LPSTR lpszSessionNameA; };
    union { LPWSTR lpszPassword; LPSTR lpszPasswordA; };
    DWORD dwReserved1, dwReserved2;
    DWORD dwUser1, dwUser2, dwUser3, dwUser4;
};

struct DPMSG_GENERIC {
    DWORD dwType;
};

struct DPMSG_DESTROYPLAYERORGROUP {
    DWORD dwType, dwPlayerType;
    DPID dpId;
    void* lpLocalData;
    DWORD dwLocalDataSize;
    void* lpRemoteData;
    DWORD dwRemoteDataSize;
    DPNAME dpnName;
    DPID dpIdParent;
    DWORD dwFlags;
};

struct DPCOMPOUNDADDRESSELEMENT {
    GUID guidDataType;
    DWORD dwDataSize;
    void* lpData;
};

STATIC_ASSERT(sizeof(DPNAME) == 16);
STATIC_ASSERT(sizeof(DPSESSIONDESC2) == 80);
STATIC_ASSERT(sizeof(DPMSG_DESTROYPLAYERORGROUP) == 52);
STATIC_ASSERT(sizeof(DPCOMPOUNDADDRESSELEMENT) == 24);

struct DPCAPS;
struct DPLCONNECTION;
struct DPLAPPINFO;
struct IDirectPlay2;

struct IDirectPlay4A : IUnknown {
    typedef BOOL (CALLBACK *PlayerCallback)(DPID, DWORD, const DPNAME*, DWORD, void*);
    typedef BOOL (CALLBACK *SessionCallback)(const DPSESSIONDESC2*, DWORD*, DWORD, void*);
    typedef BOOL (CALLBACK *ProviderCallback)(const GUID*, const void*, DWORD, const DPNAME*, DWORD, void*);

    virtual HRESULT STDMETHODCALLTYPE AddPlayerToGroup(DPID, DPID) = 0;
    virtual HRESULT STDMETHODCALLTYPE Close() = 0;
    virtual HRESULT STDMETHODCALLTYPE CreateGroup(DPID*, DPNAME*, void*, DWORD, DWORD) = 0;
    virtual HRESULT STDMETHODCALLTYPE CreatePlayer(DPID* player, DPNAME* name, HANDLE event,
                                                   void* data, DWORD size, DWORD flags) = 0;
    virtual HRESULT STDMETHODCALLTYPE DeletePlayerFromGroup(DPID, DPID) = 0;
    virtual HRESULT STDMETHODCALLTYPE DestroyGroup(DPID) = 0;
    virtual HRESULT STDMETHODCALLTYPE DestroyPlayer(DPID player) = 0;
    virtual HRESULT STDMETHODCALLTYPE EnumGroupPlayers(DPID, GUID*, PlayerCallback, void*, DWORD) = 0;
    virtual HRESULT STDMETHODCALLTYPE EnumGroups(GUID*, PlayerCallback, void*, DWORD) = 0;
    virtual HRESULT STDMETHODCALLTYPE EnumPlayers(GUID*, PlayerCallback, void*, DWORD) = 0;
    virtual HRESULT STDMETHODCALLTYPE EnumSessions(DPSESSIONDESC2* filter, DWORD timeout,
                                                   SessionCallback visit, void* context, DWORD flags) = 0;
    virtual HRESULT STDMETHODCALLTYPE GetCaps(DPCAPS*, DWORD) = 0;
    virtual HRESULT STDMETHODCALLTYPE GetGroupData(DPID, void*, DWORD*, DWORD) = 0;
    virtual HRESULT STDMETHODCALLTYPE GetGroupName(DPID, void*, DWORD*) = 0;
    virtual HRESULT STDMETHODCALLTYPE GetMessageCount(DPID, DWORD*) = 0;
    virtual HRESULT STDMETHODCALLTYPE GetPlayerAddress(DPID, void*, DWORD*) = 0;
    virtual HRESULT STDMETHODCALLTYPE GetPlayerCaps(DPID, DPCAPS*, DWORD) = 0;
    virtual HRESULT STDMETHODCALLTYPE GetPlayerData(DPID, void*, DWORD*, DWORD) = 0;
    virtual HRESULT STDMETHODCALLTYPE GetPlayerName(DPID, void*, DWORD*) = 0;
    virtual HRESULT STDMETHODCALLTYPE GetSessionDesc(void*, DWORD*) = 0;
    virtual HRESULT STDMETHODCALLTYPE Initialize(GUID*) = 0;
    virtual HRESULT STDMETHODCALLTYPE Open(DPSESSIONDESC2* session, DWORD flags) = 0;
    virtual HRESULT STDMETHODCALLTYPE Receive(DPID* from, DPID* to, DWORD flags, void* data, DWORD* size) = 0;
    virtual HRESULT STDMETHODCALLTYPE Send(DPID from, DPID to, DWORD flags, void* data, DWORD size) = 0;
    virtual HRESULT STDMETHODCALLTYPE SetGroupData(DPID, void*, DWORD, DWORD) = 0;
    virtual HRESULT STDMETHODCALLTYPE SetGroupName(DPID, DPNAME*, DWORD) = 0;
    virtual HRESULT STDMETHODCALLTYPE SetPlayerData(DPID, void*, DWORD, DWORD) = 0;
    virtual HRESULT STDMETHODCALLTYPE SetPlayerName(DPID, DPNAME*, DWORD) = 0;
    virtual HRESULT STDMETHODCALLTYPE SetSessionDesc(DPSESSIONDESC2*, DWORD) = 0;
    virtual HRESULT STDMETHODCALLTYPE AddGroupToGroup(DPID, DPID) = 0;
    virtual HRESULT STDMETHODCALLTYPE CreateGroupInGroup(DPID, DPID*, DPNAME*, void*, DWORD, DWORD) = 0;
    virtual HRESULT STDMETHODCALLTYPE DeleteGroupFromGroup(DPID, DPID) = 0;
    virtual HRESULT STDMETHODCALLTYPE EnumConnections(const GUID* application, ProviderCallback visit,
                                                      void* context, DWORD flags) = 0;
    virtual HRESULT STDMETHODCALLTYPE EnumGroupsInGroup(DPID, GUID*, PlayerCallback, void*, DWORD) = 0;
    virtual HRESULT STDMETHODCALLTYPE GetGroupConnectionSettings(DWORD, DPID, void*, DWORD*) = 0;
    virtual HRESULT STDMETHODCALLTYPE InitializeConnection(void* address, DWORD flags) = 0;
};

struct IDirectPlayLobby3A : IUnknown {
    typedef BOOL (CALLBACK *AddressCallback)(const GUID&, DWORD, const void*, void*);
    typedef BOOL (CALLBACK *AddressTypeCallback)(const GUID&, void*, DWORD);
    typedef BOOL (CALLBACK *ApplicationCallback)(const DPLAPPINFO*, void*, DWORD);

    virtual HRESULT STDMETHODCALLTYPE Connect(DWORD, IDirectPlay2**, IUnknown*) = 0;
    virtual HRESULT STDMETHODCALLTYPE CreateAddress(const GUID&, const GUID&, const void*, DWORD, void*, DWORD*) = 0;
    virtual HRESULT STDMETHODCALLTYPE EnumAddress(AddressCallback, const void*, DWORD, void*) = 0;
    virtual HRESULT STDMETHODCALLTYPE EnumAddressTypes(AddressTypeCallback, const GUID&, void*, DWORD) = 0;
    virtual HRESULT STDMETHODCALLTYPE EnumLocalApplications(ApplicationCallback, void*, DWORD) = 0;
    virtual HRESULT STDMETHODCALLTYPE GetConnectionSettings(DWORD, void*, DWORD*) = 0;
    virtual HRESULT STDMETHODCALLTYPE ReceiveLobbyMessage(DWORD, DWORD, DWORD*, void*, DWORD*) = 0;
    virtual HRESULT STDMETHODCALLTYPE RunApplication(DWORD, DWORD*, DPLCONNECTION*, HANDLE) = 0;
    virtual HRESULT STDMETHODCALLTYPE SendLobbyMessage(DWORD, DWORD, void*, DWORD) = 0;
    virtual HRESULT STDMETHODCALLTYPE SetConnectionSettings(DWORD, DWORD, DPLCONNECTION*) = 0;
    virtual HRESULT STDMETHODCALLTYPE SetLobbyMessageEvent(DWORD, DWORD, HANDLE) = 0;
    virtual HRESULT STDMETHODCALLTYPE CreateCompoundAddress(const DPCOMPOUNDADDRESSELEMENT* parts,
                                                            DWORD count, void* address, DWORD* size) = 0;
};
