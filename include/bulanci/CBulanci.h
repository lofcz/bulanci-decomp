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

extern ClassRegEntry bulanciClass;
extern "C" int __stdcall WinMain(HINSTANCE instance, HINSTANCE previous, char* commandLine, int show);

class CBulanci : public CDSApp {
public:
    enum { ScreenWidth = 800, ScreenHeight = 600 };
private:
    enum { DefaultSoundBank = 0x10004, SplashImage = 0x1013a };
    enum { HiddenCursor, GunCursor };
    friend class CLevelScript;
    friend class CDSAudioBank;
    friend class CGaming;
    CMenu* menu;
    CGame game;
    uint cursor;
    CDynPtrArray resourceBanks;
    struct SoundBankRef {
        CDSAudioBank* bank;
        SoundBankRef() : bank(0) {}
        ~SoundBankRef() {
            if (bank)
                bank->ReleaseObject();
        }
        operator CDSAudioBank*() const { return bank; }
        void Reset(CDSAudioBank* value) {
            if (bank)
                bank->ReleaseObject();
            bank = value;
        }
    } defaultSoundBank;
    CDsString commandLine;
    bool reopenLocalSession;
public:
    enum { ClassId = 2000 };
    virtual void CDSView_DispatchEvent(CDSEventRecord* event);
    virtual void Render();
    static CGame* __stdcall GetCurrentGame();
    CGame* GetGame() { return &game; }
    void OpenNetworkSession();
    void ShowSetupDialog(CDSView* parent);
    uchar* GetLobbySettings();
    uint HandleException(CDSException* error);

    static void* __cdecl CreateObject();

    virtual void SetCommandLine(const wchar_t*);
    bool StartGameAndShowPostMatchScore();
    IDSStorage* OpenPackStream(CDsString path, int embedded, int throwOnError);
    virtual void CDSApp_PreCreateHook();
    virtual void CDSApp_RouteSyntheticCloseEvent(ushort message, uint first, uint second);
    CBulanci();
    virtual ClassRegEntry* GetObjectClassTable();
    virtual uint GetCursor(const int* point);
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

struct FILETIME {
    DWORD dwLowDateTime;
    DWORD dwHighDateTime;
};

struct WIN32_FIND_DATAW {
    DWORD dwFileAttributes;
    FILETIME ftCreationTime, ftLastAccessTime, ftLastWriteTime;
    DWORD nFileSizeHigh, nFileSizeLow, dwReserved0, dwReserved1;
    wchar_t cFileName[260];
    wchar_t cAlternateFileName[14];
};
STATIC_ASSERT(sizeof(WIN32_FIND_DATAW) == 0x250);

extern "C" __declspec(dllimport) BOOL __stdcall FindNextFileW(HANDLE handle, WIN32_FIND_DATAW* data);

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
        __declspec(noreturn) void ThrowRegKeyException(LSTATUS error, const wchar_t* name);
        void WriteBinary(const wchar_t* name, IDSStream* stream);
    private:
        Key(const Key&);
        Key& operator=(const Key&);
    };

    STATIC_ASSERT(sizeof(Key) == 8);
}
