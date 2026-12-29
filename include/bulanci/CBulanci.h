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

class CDSAudioPlayer;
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
    CDSException::Error HandleException(CDSException* error);

    static void* __cdecl CreateObject();

    virtual void SetCommandLine(const wchar_t*);
    bool StartGameAndShowPostMatchScore();
    enum PackLocation { ExternalPack, EmbeddedPack };
    enum PackErrorPolicy { SkipInvalidPack, ReportPackError };
    IDSStorage* OpenPackStream(CDsString path, PackLocation location, PackErrorPolicy policy);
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
