#ifndef _C_BULANCI
#define _C_BULANCI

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

// !DECL 0x0047aff0 BEGIN
extern ClassRegEntry bulanciClass;
// !DECL 0x0047aff0 END
// !DECL 0x0047de40 BEGIN
// !DECL 0x0047de40 END
// !DECL 0x00402680 BEGIN
extern "C" int __stdcall WinMain(HINSTANCE instance, HINSTANCE previous, char* commandLine, int show);
// !DECL 0x00402680 END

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
    // !DECL 0x00401040 BEGIN
    virtual void CDSView_DispatchEvent(CDSEventRecord* event);
    // !DECL 0x00401040 END
    // !DECL 0x004167d0 BEGIN
    virtual void Render();
    // !DECL 0x004167d0 END
    // !DECL 0x00401280 BEGIN
    static CGame* __stdcall GetCurrentGame();
    // !DECL 0x00401280 END
    CGame* GetGame() { return &game; }
    // !DECL 0x00401af0 BEGIN
    void OpenNetworkSession();
    // !DECL 0x00401af0 END
    // !DECL 0x00402290 BEGIN
    void ShowSetupDialog(CDSView* parent);
    // !DECL 0x00402290 END
    // !DECL 0x00401050 BEGIN
    uchar* GetLobbySettings();
    // !DECL 0x00401050 END
    // !DECL 0x00401a70 BEGIN
    uint HandleException(CDSException* error);
    // !DECL 0x00401a70 END

    // !DECL 0x00402a90 BEGIN
    static void* __cdecl CreateObject();
    // !DECL 0x00402a90 END

    // !DECL 0x00401970 BEGIN
    virtual void SetCommandLine(const wchar_t*);
    // !DECL 0x00401970 END
    // !DECL 0x00401be0 BEGIN
    bool StartGameAndShowPostMatchScore();
    // !DECL 0x00401be0 END
    // !DECL 0x00401d80 BEGIN
    IDSStorage* OpenPackStream(CDsString path, int embedded, int throwOnError);
    // !DECL 0x00401d80 END
    // !DECL 0x00402180 BEGIN
    virtual void CDSApp_PreCreateHook();
    // !DECL 0x00402180 END
    // !DECL 0x00402490 BEGIN
    virtual void CDSApp_RouteSyntheticCloseEvent(ushort message, uint first, uint second);
    // !DECL 0x00402490 END
    // !DECL 0x004026f0 BEGIN
    CBulanci();
    // !DECL 0x004026f0 END
    // !DECL 0x00402830 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x00402830 END
    // !DECL 0x00402840 BEGIN
    virtual uint GetCursor(const int* point);
    // !DECL 0x00402840 END
    // !DECL 0x00402850 BEGIN
    // !DECL 0x00402850 END
    // !DECL 0x00402860 BEGIN
    // !DECL 0x00402860 END
    // !DECL 0x00402870 BEGIN
    // !DECL 0x00402870 END
    // !DECL 0x004028d0 BEGIN
    virtual ~CBulanci();
    // !DECL 0x004028d0 END
    // !DECL 0x00402990 BEGIN
    CDSPtrSlotVec* BuildResourceBank(const uint* keys, int count, IDSStorage* storage);
    // !DECL 0x00402990 END
    // !DECL 0x00402b00 BEGIN
    // !DECL 0x00402b00 END
    // !DECL 0x00402b20 BEGIN
    virtual void OnCreate();
    // !DECL 0x00402b20 END
    // !DECL 0x00402bc0 BEGIN
    void ReleaseResourceBank(CDSPtrSlotVec* bank);
    // !DECL 0x00402bc0 END
    // !DECL 0x00402c30 BEGIN
    virtual void ReleaseObject();
    // !DECL 0x00402c30 END
    // !DECL 0x00402df0 BEGIN
    // !DECL 0x00402df0 END
    // !DECL 0x00402e00 BEGIN
    // !DECL 0x00402e00 END
    // !DECL 0x00402e10 BEGIN
    // !DECL 0x00402e10 END
    // !DECL 0x004049c0 BEGIN
    // !DECL 0x004049c0 END
    // !DECL 0x004049d0 BEGIN
    // !DECL 0x004049d0 END
    // !DECL 0x00422550 BEGIN
    static CDSAudioPlayer* CreateAudioPlayerFromResource(uint channel, uint key, uint pan,
                                                         IDSEventHandler* receiver, bool preload);
    // !DECL 0x00422550 END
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
    // !DECL 0x004331e0 BEGIN
    void Close();
    // !DECL 0x004331e0 END
    // !DECL 0x00401450 BEGIN
    ~CDSFileFind();
    // !DECL 0x00401450 END
    // !DECL 0x004013b0 BEGIN
    explicit CDSFileFind(CDsString pattern);
    // !DECL 0x004013b0 END
    // !DECL 0x004014b0 BEGIN
    CDsString GetPath() const;
    // !DECL 0x004014b0 END
    // !DECL 0x00433320 BEGIN
    void FindFirst(CDsString pattern);
    // !DECL 0x00433320 END
};

namespace BulanciRegistry {
    struct Key {
        HKEY handle;
        CDsString path;

        Key() : handle(0) {}
        // !DECL 0x00438160 BEGIN
        void ReadBinary(const wchar_t* name, IDSStream* stream);
        // !DECL 0x00438160 END
        // !DECL 0x00409510 BEGIN
        Key(HKEY root, CDsString subkey, REGSAM access);
        // !DECL 0x00409510 END
        // !DECL 0x004095b0 BEGIN
        ~Key() {
            if (handle)
                Close();
        }
        // !DECL 0x004095b0 END
        // !DECL 0x00437b00 BEGIN
        void Close();
        // !DECL 0x00437b00 END
        // !DECL 0x00437d60 BEGIN
        void Create(HKEY root, CDsString subkey, REGSAM access);
        // !DECL 0x00437d60 END
        // !DECL 0x00437fb0 BEGIN
        void WriteDword(const wchar_t* name, uint value);
        // !DECL 0x00437fb0 END
        // !DECL 0x00437f40 BEGIN
        uint ReadDword(const wchar_t* name);
        // !DECL 0x00437f40 END
        // !DECL 0x00437e20 BEGIN
        void Open(HKEY root, CDsString subkey, REGSAM access);
        // !DECL 0x00437e20 END
        // !DECL 0x00437ed0 BEGIN
        __declspec(noreturn) void ThrowRegKeyException(LSTATUS error, const wchar_t* name);
        // !DECL 0x00437ed0 END
        // !DECL 0x00437fe0 BEGIN
        void WriteBinary(const wchar_t* name, IDSStream* stream);
        // !DECL 0x00437fe0 END
    private:
        Key(const Key&);
        Key& operator=(const Key&);
    };

    STATIC_ASSERT(sizeof(Key) == 8);
}

#endif
