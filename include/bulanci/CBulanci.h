#pragma once

#include <globals.h>
#include "CDsString.h"
#include "CDynPtrArray.h"
#include "CDSChain.h"
#include "IDSStream.h"
#include "CDSApp.h"
#include "CBulanciConfigStore.h"
#include "CGame.h"
#include "CDSAudioBank.h"

class CMenu;

extern "C" int __stdcall WinMain(HINSTANCE instance, HINSTANCE previous, char* commandLine, int show);

class CBulanci : public CDSApp {
public:
    enum { ScreenWidth = 800, ScreenHeight = 600, ModulePathCapacity = 4096 };
private:
    enum { HiddenCursor = NoCursor, GunCursor };
    enum { SplashDurationMs = 4000 };
    static const wchar_t* registryKey;
    static uint startupResources[];
    friend class CDSAudioBank;
    friend class CGaming;
    CMenu* menu;
    CGame game;
    uint cursor;
    CDynPtrArray resourceBanks;
    CDSReference<CDSAudioBank> defaultSoundBank;
    CDsString commandLine;
    bool reopenLocalSession;
public:
    enum { ClassId = 2000 };
    static ClassRegEntry classInfo;
    virtual void HandleEvent(CDSEventRecord* event);
    virtual void Render();
    static CBulanci* GetApp() { return static_cast<CBulanci*>(dsApp); }
    static const wchar_t* RegistryKey() { return registryKey; }
    static CGame* __stdcall GetCurrentGame();
    CGame* GetGame() { return &game; }
    void OpenNetworkSession();
    void ShowSetupDialog(CDSView* parent);
    CBulanciConfigStore::LobbyOptions* GetLobbySettings();
    uint HandleException(CDSException* error);

    static void* __cdecl CreateObject();

    virtual void SetCommandLine(const wchar_t*);
    bool StartGameAndShowPostMatchScore();
    IDSStorage* OpenPackStream(CDsString path, int embedded, int throwOnError);
    virtual void BeforeCreate();
    virtual void OnCommand(ushort message, uint first, uint second);
    CBulanci();
    virtual ClassRegEntry* GetObjectClassTable();
    virtual uint GetCursor(const IDSImage::Point* point);
    virtual ~CBulanci();
    CDSPtrSlotVec* BuildResourceBank(const uint* keys, int count, IDSStorage* storage);
    virtual void OnCreate();
    void ReleaseResourceBank(CDSPtrSlotVec* bank);
    virtual void ReleaseObject();
    static CDSAudioPlayer* CreateAudioPlayerFromResource(uint channel, uint key, uint pan,
                                                         IDSEventHandler* receiver, bool preload);
};

STATIC_ASSERT(sizeof(CDSApp) == 0x280);
STATIC_ASSERT(sizeof(CBulanci) == 0x4cc);

STATIC_ASSERT(sizeof(WIN32_FIND_DATAW) == 0x250);

class CDSFileFind {
    CDsString directory;
    WIN32_FIND_DATAW data;
    HANDLE handle;
    bool found;
public:
    bool Found() const { return found; }
    void Next() { found = FindNextFileW(handle, &data) != 0; }
    void Close();
    ~CDSFileFind();
    explicit CDSFileFind(CDsString pattern);
    CDsString GetPath() const;
    void FindFirst(CDsString pattern);
};

namespace BulanciRegistry {
    struct Key {
        HKEY handle;
        CDsString path;

        Key() : handle(0) {}
        void ReadBinary(const wchar_t* name, IDSStream* stream);
        Key(HKEY root, CDsString subkey, REGSAM access);
        ~Key() {
            if (handle)
                Close();
        }
        void Close();
        void Create(HKEY root, CDsString subkey, REGSAM access);
        void WriteDword(const wchar_t* name, uint value);
        uint ReadDword(const wchar_t* name);
        void Open(HKEY root, CDsString subkey, REGSAM access);
        __declspec(noreturn) void ThrowRegKeyException(LONG error, const wchar_t* name);
        void WriteBinary(const wchar_t* name, IDSStream* stream);
    private:
        Key(const Key&);
        Key& operator=(const Key&);
    };

    STATIC_ASSERT(sizeof(Key) == 8);
}
