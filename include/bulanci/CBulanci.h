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

class CBulanci : public CDSApp {
	friend class CLevelScript;
	friend class CDSAudioBank;
	friend class CHistoryDlg;
	CMenu* menu;
	CGame game;
	uint cursor;
	CDynPtrArray resourceBanks;
	struct ResourceReference {
		CDSAudioBank* value;
		ResourceReference() : value(0) {}
		~ResourceReference() {
			if (value)
				value->ReleaseObject();
		}
	} cachedResource;
	CDsString commandLine;
	bool showScore;
public:
	// !DECL 0x00401280 BEGIN
	/* 401280 */ static CGame* __stdcall GetCurrentGame();
	// !DECL 0x00401280 END
	CGame* GetGame() { return &game; }
	// !DECL 0x00401af0 BEGIN
	/* 401AF0 */ void OpenNetworkSession();
	// !DECL 0x00401af0 END
	// !DECL 0x00402290 BEGIN
	/* 402290 */ void ShowSetupDialog(CDSView* parent);
	// !DECL 0x00402290 END
	// !DECL 0x00401050 BEGIN
	/* 401050 */ uchar* GetLobbySettings();
	// !DECL 0x00401050 END
    // !DECL 0x00401a70 BEGIN
    /* 401A70 */ uint HandleException(CDSException* error);
    // !DECL 0x00401a70 END

	// !DECL 0x00402a90 BEGIN
	static void* __cdecl CreateObject();
	// !DECL 0x00402a90 END

	// !DECL 0x00401970 BEGIN
	/* 401970 */ virtual void SetCommandLine(const wchar_t*);
	// !DECL 0x00401970 END
	// !DECL 0x00401be0 BEGIN
	/* 401BE0 */ bool StartGameAndShowPostMatchScore();
	// !DECL 0x00401be0 END
	// !DECL 0x00401d80 BEGIN
	/* 401D80 */ IDSStorage* OpenPackStream(CDsString path, int embedded, int throwOnError);
	// !DECL 0x00401d80 END
	// !DECL 0x00402180 BEGIN
	/* 402180 */ virtual void CDSApp_PreCreateHook();
	// !DECL 0x00402180 END
	// !DECL 0x00402490 BEGIN
	/* 402490 */ virtual void CDSApp_RouteSyntheticCloseEvent(ushort message, uint first, uint second);
	// !DECL 0x00402490 END
	// !DECL 0x004026f0 BEGIN
	/* 4026F0 */ CBulanci();
	// !DECL 0x004026f0 END
	// !DECL 0x00402830 BEGIN
	/* 402830 */ virtual char** GetObjectClassTable();
	// !DECL 0x00402830 END
	// !DECL 0x00402840 BEGIN
	/* 402840 */ virtual uint GetCursor(const int* point);
	// !DECL 0x00402840 END
	// !DECL 0x00402850 BEGIN
	// Generated from the virtual destructor.
	// !DECL 0x00402850 END
	// !DECL 0x00402860 BEGIN
	// Generated from the virtual destructor.
	// !DECL 0x00402860 END
	// !DECL 0x00402870 BEGIN
	// Generated from the virtual destructor.
	// !DECL 0x00402870 END
	// !DECL 0x00402880 BEGIN
	/* 402880 */ uchar* GetEventHandlerTypeInfo();
	// !DECL 0x00402880 END
	// !DECL 0x00402890 BEGIN
	/* 402890 */ uchar* GetUserDataTypeInfo();
	// !DECL 0x00402890 END
	// !DECL 0x004028d0 BEGIN
	/* 4028D0 */ virtual ~CBulanci();
	// !DECL 0x004028d0 END
	// !DECL 0x00402990 BEGIN
	/* 402990 */ CDSPtrSlotVec* BuildResourceBank(const uint* keys, int count, IDSStorage* storage);
	// !DECL 0x00402990 END
	// !DECL 0x00402b00 BEGIN
	// Generated from the virtual destructor.
	// !DECL 0x00402b00 END
	// !DECL 0x00402b20 BEGIN
	/* 402B20 */ virtual void OnCreate();
	// !DECL 0x00402b20 END
	// !DECL 0x00402bc0 BEGIN
	/* 402BC0 */ void ReleaseResourceBank(CDSPtrSlotVec* bank);
	// !DECL 0x00402bc0 END
	// !DECL 0x00402c30 BEGIN
	/* 402C30 */ virtual void ReleaseObject();
	// !DECL 0x00402c30 END
	// !DECL 0x00402df0 BEGIN
	// Generated from ReleaseObject.
	// !DECL 0x00402df0 END
	// !DECL 0x00402e00 BEGIN
	// Generated from ReleaseObject.
	// !DECL 0x00402e00 END
	// !DECL 0x00402e10 BEGIN
	// Generated from ReleaseObject.
	// !DECL 0x00402e10 END
	// !DECL 0x004049c0 BEGIN
	// Generated from CDSView::GetOwner.
	// !DECL 0x004049c0 END
	// !DECL 0x004049d0 BEGIN
	// Generated from CDSView::GetOwner.
	// !DECL 0x004049d0 END
	// !DECL 0x00413940 BEGIN
	/* 413940 */ uint CGame_FindLevelScoreInChain(uchar param_1);
	// !DECL 0x00413940 END
	// !DECL 0x0041408a BEGIN
	/* 41408A */ uchar Catch_0041408a();
	// !DECL 0x0041408a END
	// !DECL 0x00416770 BEGIN
	/* 416770 */ uchar CDSView_OnMouseStub();
	// !DECL 0x00416770 END
	// !DECL 0x0041b390 BEGIN
	/* 41B390 */ uchar CBulanci_RegisterPlayerAndRespawn(CBulanek* param_1);
	// !DECL 0x0041b390 END
	// !DECL 0x0041b821 BEGIN
	/* 41B821 */ uchar Catch_0041b821();
	// !DECL 0x0041b821 END
	// !DECL 0x0041cfb0 BEGIN
	/* 41CFB0 */ uchar CBulanci_AllocAnimFromSprite(uint* param_1, uint param_2, char param_3);
	// !DECL 0x0041cfb0 END
	// !DECL 0x0041d2e0 BEGIN
	/* 41D2E0 */ void CGaming_LoadLevelAssetAndMusic(uchar param_1);
	// !DECL 0x0041d2e0 END
	// !DECL 0x0041d580 BEGIN
	/* 41D580 */ uchar Catch_0041d580();
	// !DECL 0x0041d580 END
	// !DECL 0x0041d59d BEGIN
	/* 41D59D */ uint Catch_0041d59d();
	// !DECL 0x0041d59d END
	// !DECL 0x00420455 BEGIN
	/* 420455 */ uchar Catch_00420455();
	// !DECL 0x00420455 END
	// !DECL 0x00422550 BEGIN
	/* 422550 */ static CDSAudioPlayer* CreateAudioPlayerFromResource(uint channel, uint key, uint position, IDSEventHandler* receiver, bool loop);
	// !DECL 0x00422550 END
	// !DECL 0x00427e30 BEGIN
	/* 427E30 */ CShotCounter* CShotCounterCtor(int param_1, uint param_2);
	// !DECL 0x00427e30 END
	// !DECL 0x004280f0 BEGIN
	/* 4280F0 */ uchar CPanelCtor(uint param_1);
	// !DECL 0x004280f0 END
	// !DECL 0x0042c540 BEGIN
	/* 42C540 */ uchar CDSView_AdjustAnchoredEdge(int* param_1, int param_2, int param_3);
	// !DECL 0x0042c540 END
	// !DECL 0x004332d0 BEGIN
	/* 4332D0 */ void CDSRect_ClampToBounds(int* param_1, int* param_2);
	// !DECL 0x004332d0 END
	// !DECL 0x004482f0 BEGIN
	/* 4482F0 */ static uchar swap();
	// !DECL 0x004482f0 END
	// !DECL 0x00448320 BEGIN
	/* 448320 */ static uchar shortsort(uchar* param_1, uchar* param_2, int param_3, uchar* param_4);
	// !DECL 0x00448320 END
	// !DECL 0x004483b0 BEGIN
	/* 4483B0 */ static void _qsort(void* param_1, size_t param_2, size_t param_3, _PtFuncCompare* param_4);
	// !DECL 0x004483b0 END
	// !DECL 0x0044877d BEGIN
	/* 44877D */ static wchar_t* _wcsrchr(wchar_t* param_1, wchar_t param_2);
	// !DECL 0x0044877d END

};

STATIC_ASSERT(sizeof(CDSApp) == 0x280);
STATIC_ASSERT(sizeof(CBulanci) == 0x4cc);

struct WIN32_FIND_DATAW {
    DWORD attributes;
    struct FileTime { DWORD low, high; } creation, access, write;
    DWORD sizeHigh, sizeLow, reserved0, reserved1;
    wchar_t cFileName[260];
    wchar_t alternateFileName[14];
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
		uint handle;
		CDsString path;

		Key() : handle(0) {}
		// !DECL 0x00438160 BEGIN
		/* 438160 */ void ReadBinary(const wchar_t* name, IDSStream* stream);
		// !DECL 0x00438160 END
		// !DECL 0x00409510 BEGIN
		/* 409510 */ Key(uint root, CDsString subkey, uint access);
		// !DECL 0x00409510 END
		// !DECL 0x004095b0 BEGIN
		/* 4095B0 */ ~Key() {
            if (handle)
                Close();
        }
		// !DECL 0x004095b0 END
		// !DECL 0x00437b00 BEGIN
		/* 437B00 */ void Close();
		// !DECL 0x00437b00 END
		// !DECL 0x00437d60 BEGIN
		/* 437D60 */ void Create(uint root, CDsString subkey, uint access);
		// !DECL 0x00437d60 END
		// !DECL 0x00437fb0 BEGIN
		/* 437FB0 */ void WriteDword(const wchar_t* name, uint value);
		// !DECL 0x00437fb0 END
		// !DECL 0x00437f40 BEGIN
		/* 437F40 */ uint ReadDword(const wchar_t* name);
		// !DECL 0x00437f40 END
		// !DECL 0x00437e20 BEGIN
		/* 437E20 */ void Open(uint root, CDsString subkey, uint access);
		// !DECL 0x00437e20 END
		// !DECL 0x00437ed0 BEGIN
		/* 437ED0 */ __declspec(noreturn) void ThrowRegKeyException(long error, const wchar_t* name);
		// !DECL 0x00437ed0 END
		// !DECL 0x00437fe0 BEGIN
		/* 437FE0 */ void WriteBinary(const wchar_t* name, IDSStream* stream);
		// !DECL 0x00437fe0 END
	private:
		Key(const Key&);
		Key& operator=(const Key&);
	};

	STATIC_ASSERT(sizeof(Key) == 8);
}

#endif
