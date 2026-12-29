#ifndef _C_BULANCI
#define _C_BULANCI

#include <globals.h>

#include "CDsString.h"
#include "CDynPtrArray.h"
#include "CDSChain.h"
#include "IDSStream.h"

#include "CDSApp.h"
#include "CGame.h"

class CBulanci : public CDSApp {
	friend class CLevelScript;
	CMenu* menu;
	CGame game;
	uint cursor;
	CDynPtrArray resourceBanks;
	struct ResourceReference {
		CDSRegisteredObject* value;
		ResourceReference() : value(0) {}
		~ResourceReference() {
			if (value)
				value->objectVtable->release(value);
		}
	} cachedResource;
	CDsString commandLine;
	bool showScore;
public:
	CGame* GetGame() { return &game; }

	// !DECL 0x00402a90 BEGIN
	static void* __cdecl CreateObject();
	// !DECL 0x00402a90 END

	// !DECL 0x00401970 BEGIN
	/* 401970 */ void SetCommandLine(const wchar_t*);
	// !DECL 0x00401970 END
	// !DECL 0x00401be0 BEGIN
	/* 401BE0 */ void CBulanci_StartGameAndShowPostMatchScore(uchar param_1);
	// !DECL 0x00401be0 END
	// !DECL 0x00401c30 BEGIN
	/* 401C30 */ uchar* Catch_00401c30();
	// !DECL 0x00401c30 END
	// !DECL 0x00401c59 BEGIN
	/* 401C59 */ bool CBulanci_ShowPostMatchScoreModal();
	// !DECL 0x00401c59 END
	// !DECL 0x00401d80 BEGIN
	/* 401D80 */ CDSStreamStorage* CBulanci_OpenPackStream(void* param_1, void* param_2);
	// !DECL 0x00401d80 END
	// !DECL 0x0040214f BEGIN
	/* 40214F */ uint Catch_0040214f();
	// !DECL 0x0040214f END
	// !DECL 0x00402180 BEGIN
	/* 402180 */ void CBulanci_InitResourceBank(uchar param_1);
	// !DECL 0x00402180 END
	// !DECL 0x00402490 BEGIN
	/* 402490 */ uchar CBulanci_OnEvent_MenuStateMachine(ushort param_1, uint param_2);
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
	/* 402B20 */ uchar CBulanci_OnCreate(uint param_1);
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
	// !DECL 0x004096d0 BEGIN
	/* 4096D0 */ void CScore_AllocStaticTextAt(CScoreItem* param_1, int* param_2, int* param_3, uint* param_4, char param_5, char param_6);
	// !DECL 0x004096d0 END
	// !DECL 0x00409bc0 BEGIN
	/* 409BC0 */ void CScore_RenderHighScoreRow(CScoreItem* param_1, int* param_2, int* param_3, char* param_4, char param_5);
	// !DECL 0x00409bc0 END
	// !DECL 0x0040a0b0 BEGIN
	/* 40A0B0 */ void CBulanci_BuildLevelResourceTable(CBulanciConfigStore* param_1);
	// !DECL 0x0040a0b0 END
	// !DECL 0x0040abc0 BEGIN
	/* 40ABC0 */ uchar CLoadingLevel_SetProgress(uint param_1, uint param_2);
	// !DECL 0x0040abc0 END
	// !DECL 0x00410e20 BEGIN
	/* 410E20 */ uchar CGameCounterCtor(uchar param_1);
	// !DECL 0x00410e20 END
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
	/* 422550 */ static void* CDSAudioPlayer_CreateFromResource(uchar* param_1, uint param_2, int param_3, void* param_4, char param_5);
	// !DECL 0x00422550 END
	// !DECL 0x00423f70 BEGIN
	/* 423F70 */ uchar CMenu_EnableAllRuch(char param_1);
	// !DECL 0x00423f70 END
	// !DECL 0x004252a0 BEGIN
	/* 4252A0 */ void CMenu_LoadBackgroundMusic(uint param_1);
	// !DECL 0x004252a0 END
	// !DECL 0x004252f0 BEGIN
	/* 4252F0 */ uchar CMenu_SetDayNightBg(char param_1);
	// !DECL 0x004252f0 END
	// !DECL 0x00425400 BEGIN
	/* 425400 */ uchar CMenu_PollDayNight(char param_1);
	// !DECL 0x00425400 END
	// !DECL 0x00427e30 BEGIN
	/* 427E30 */ CShotCounter* CShotCounterCtor(int param_1, uint param_2);
	// !DECL 0x00427e30 END
	// !DECL 0x004280f0 BEGIN
	/* 4280F0 */ uchar CPanelCtor(uint param_1);
	// !DECL 0x004280f0 END
	// !DECL 0x00429990 BEGIN
	/* 429990 */ uchar CDSApp_InitDirectDraw(uint param_1);
	// !DECL 0x00429990 END
	// !DECL 0x00429a80 BEGIN
	/* 429A80 */ uchar CDSApp_RefreshBlitDestRect(int param_1);
	// !DECL 0x00429a80 END
	// !DECL 0x00429af0 BEGIN
	/* 429AF0 */ int CDSApp_CreateDirectInputDevice(int param_1, int param_2, int param_3);
	// !DECL 0x00429af0 END
	// !DECL 0x00429b90 BEGIN
	/* 429B90 */ uchar CBulanci_ReleasePrimarySurface(int param_1);
	// !DECL 0x00429b90 END
	// !DECL 0x00429bb0 BEGIN
	/* 429BB0 */ uchar CDSApp_OnDestroy(uchar param_1);
	// !DECL 0x00429bb0 END
	// !DECL 0x0042a1c0 BEGIN
	/* 42A1C0 */ uchar CBulanci_RebuildBackBufferSurface(uchar param_1);
	// !DECL 0x0042a1c0 END
	// !DECL 0x0042a330 BEGIN
	/* 42A330 */ uchar CBulanci_ResizeClientAndDisplayMode(int* param_1, int param_2, int param_3, int* param_4);
	// !DECL 0x0042a330 END
	// !DECL 0x0042a500 BEGIN
	/* 42A500 */ uchar CDSApp_SetWindowed(uchar param_1);
	// !DECL 0x0042a500 END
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

	// !DECL 0x0042a210 BEGIN
	/* 42A210 */ void CDSApp_OnCreate();
	// !DECL 0x0042a210 END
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

class CDSFileFind {
    CDsString directory;
    WIN32_FIND_DATAW data;
    HANDLE handle;
    bool found;
public:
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

#pragma pack(push, 1)
struct CBulanciConfigStore {
    struct Level {
        uint key;
        int sortOrder;
        CDsString title;
        CDSStreamReference<IDSStorage> storage;
        CDsString name;

        // !DECL 0x004097f0 BEGIN
        ~Level();
        // !DECL 0x004097f0 END
    };

    struct ControlProfile { uchar keys[6]; };
    // !DECL 0x00408ff0 BEGIN
    /* 408FF0 */ static int __cdecl CompareLevels(const void* first, const void* second);
    // !DECL 0x00408ff0 END
    // !DECL 0x004090c0 BEGIN
    /* 4090C0 */ void ClearProfiles();
    // !DECL 0x004090c0 END
    // !DECL 0x00409cd0 BEGIN
    /* 409CD0 */ void SaveConfigToRegistry();
    // !DECL 0x00409cd0 END
    // !DECL 0x00409f20 BEGIN
    /* 409F20 */ void ClearLevels();
    // !DECL 0x00409f20 END
    // !DECL 0x00409f60 BEGIN
    /* 409F60 */ void EnumerateLevelScripts(IDSStorage* storage);
    // !DECL 0x00409f60 END
    // !DECL 0x0040a290 BEGIN
    /* 40A290 */ void InstallFactoryDefaults();
    // !DECL 0x0040a290 END
    // !DECL 0x0040a380 BEGIN
    /* 40A380 */ ~CBulanciConfigStore();
    // !DECL 0x0040a380 END
    // !DECL 0x0040a440 BEGIN
    /* 40A440 */ void LoadConfigFromRegistry();
    // !DECL 0x0040a440 END
    struct Binding {
        uchar primary;
        uchar secondary;
        CDsString label;
    };

    uint localPlayerId;
    uchar signature;
    uchar reserved[8];
    Binding bindings[6];
    uchar options[4];
    CDynPtrArray levels;
    CDsString configTail;
    int panBinding;
    int reservedAudio[2];
    uchar committed;
    struct OptionBlock { uchar flags[2]; int limits[3]; } optionBlock;
    CDSChain chain;
    uchar hydrated;
    CDynPtrArray profiles;
    int ProfileCount() const { return profiles.size; }
    ControlProfile* ProfileAt(uint index) const { return static_cast<ControlProfile*>(profiles.entries[index]); }
    uchar padding[27];
};
#pragma pack(pop)

STATIC_ASSERT(sizeof(CBulanciConfigStore::Binding) == 6);
STATIC_ASSERT(sizeof(CBulanciConfigStore) == 0xa4);

#endif
