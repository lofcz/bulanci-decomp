#include "CBulanci.h"

// !PROLOGUE BEGIN
#include "_Globals.h"
#include "CDSEasyMemStream.h"
#include "CDSGZipStream.h"
#include "CDSSimpleException.h"
#include "CDSException.h"
#include "IDSStream.h"

CBulanci::CBulanci(const CBulanci& other) : m_ptr(0) {
	*this = other;
}

CBulanci& CBulanci::operator=(const CBulanci& other) {
	if (this != &other)
		reinterpret_cast<_Globals*>(this)->CDsStringAssignFromHandle(
		    reinterpret_cast<uint*>(const_cast<CBulanci*>(&other)));
	return *this;
}

CBulanci::~CBulanci() {
	if (m_ptr)
		reinterpret_cast<_Globals*>(reinterpret_cast<StringHeader*>(m_ptr) - 1)->CDsStringReleaseHeader();
}

namespace BulanciRegistry {
Key::Key() {
	const uint localMachine = 0x80000002;
	const uint allAccess = 0xf003f;
	short* subkey = *reinterpret_cast<short**>(&PTR_u_Software_SleepTeam_Bulanci_0047f66c_004ae000);
	reinterpret_cast<_Globals*>(this)->CDSRegKey_ctor(localMachine, subkey, allAccess);
}

Key::~Key() {
	if (handle)
		reinterpret_cast<_Globals*>(this)->CDSRegKey_CloseKey();
}

MemoryStream::MemoryStream() {
	reinterpret_cast<CDSEasyMemStream*>(this)->CDSEasyMemStream_ctor(
	    reinterpret_cast<uchar*>(0x1000), 0x800);
}

MemoryStream::~MemoryStream() {
	reinterpret_cast<CDSEasyMemStream*>(this)->CDSEasyMemStream_dtor();
}

GZipStream::GZipStream(IDSStream* source) {
	reinterpret_cast<CBulanci*>(this)->CDSGZipStream_Ctor(source, 0);
}

GZipStream::~GZipStream() {
	reinterpret_cast<CDSGZipStream*>(this)->CDSGZipStream_dtor();
}

void GZipStream::read(void* data, uint size) {
	reinterpret_cast<CDSGZipStream*>(stream())->ReadBytes(data, size);
}
}
// !PROLOGUE END

// !FUNC 0x00401350 BEGIN
/* 401350-4013A7 00057 */
int* CBulanci::CBulanci_GetPathExtension(int* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00401350 END

// !FUNC 0x004013b0 BEGIN
/* 4013B0-401442 00092 */
uchar CBulanci::CBulanci_DirEnumCtx_ctor(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x004013b0 END

// !FUNC 0x004014b0 BEGIN
/* 4014B0-401516 00066 */
short** CBulanci::CBulanci_DirEnumCtx_FormatCurrentPath(short** param_1) { STUB_BODY(); return 0; }
// !FUNC 0x004014b0 END


// !FUNC 0x00401970 BEGIN
/* 401970-401A02 00092 */
void CBulanci::CBulanci_SetCmdLine(uchar param_1, void* param_2) { STUB_BODY(); }
// !FUNC 0x00401970 END

// !FUNC 0x00401be0 BEGIN
/* 401BE0-401C30 00050 */
void CBulanci::CBulanci_StartGameAndShowPostMatchScore(uchar param_1) { STUB_BODY(); }
// !FUNC 0x00401be0 END

// !FUNC 0x00401c30 BEGIN
/* 401C30-401C4B 0001B */
uchar* CBulanci::Catch_00401c30() { STUB_BODY(); return 0; }
// !FUNC 0x00401c30 END

// !FUNC 0x00401c59 BEGIN
/* 401C59-401CF4 0009B */
bool CBulanci::CBulanci_ShowPostMatchScoreModal() { STUB_BODY(); return 0; }
// !FUNC 0x00401c59 END

// !FUNC 0x00401d80 BEGIN
/* 401D80-40214F 003CF */
CDSStreamStorage* CBulanci::CBulanci_OpenPackStream(void* param_1, void* param_2) { STUB_BODY(); return 0; }
// !FUNC 0x00401d80 END

// !FUNC 0x0040214f BEGIN
/* 40214F-402176 00027 */
uint CBulanci::Catch_0040214f() { STUB_BODY(); return 0; }
// !FUNC 0x0040214f END

// !FUNC 0x00402180 BEGIN
/* 402180-402285 00105 */
void CBulanci::CBulanci_InitResourceBank(uchar param_1) { STUB_BODY(); }
// !FUNC 0x00402180 END

// !FUNC 0x00402490 BEGIN
/* 402490-40267F 001EF */
uchar CBulanci::CBulanci_OnEvent_MenuStateMachine(ushort param_1, uint param_2) { STUB_BODY(); return 0; }
// !FUNC 0x00402490 END

// !FUNC 0x004026f0 BEGIN
/* 4026F0-402828 00138 */
void* CBulanci::CBulanci_ctor(void* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x004026f0 END

// !FUNC 0x00402830 BEGIN
/* 402830-402836 00006 */
uchar* CBulanci::CBulanci_GetAppDescriptor() {
    return reinterpret_cast<uchar*>(&DAT_004b3300);
}
// !FUNC 0x00402830 END

// !FUNC 0x00402840 BEGIN
/* 402840-402849 00009 */
uint CBulanci::CBulanci_GetDataKindStubZero(int param_1) {
    return *reinterpret_cast<uint*>(reinterpret_cast<char*>(this) + 0x4ac);
}
// !FUNC 0x00402840 END

// !FUNC 0x00402850 BEGIN
/* 402850-402858 00008 */
uchar CBulanci::CBulanci_DtorScalar_thunk_Sub4(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00402850 END

// !FUNC 0x00402860 BEGIN
/* 402860-402868 00008 */
uchar CBulanci::CBulanci_DtorScalar_thunk_Sub10(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00402860 END

// !FUNC 0x00402870 BEGIN
/* 402870-402878 00008 */
uchar CBulanci::CBulanci_DtorScalar_thunk_Sub18(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00402870 END

// !FUNC 0x00402880 BEGIN
/* 402880-402886 00006 */
uchar* CBulanci::CBulanci_GetClassTable() {
    return reinterpret_cast<uchar*>(&DAT_004b7c38);
}
// !FUNC 0x00402880 END

// !FUNC 0x00402890 BEGIN
/* 402890-402896 00006 */
uchar* CBulanci::CDSReferenced_GetTypeInfo_Base() {
    return reinterpret_cast<uchar*>(&DAT_004b7c50);
}
// !FUNC 0x00402890 END

// !FUNC 0x004028a0 BEGIN
/* 4028A0-4028CA 0002A */
uint CBulanci::CDSView_HitTest(int* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x004028a0 END

// !FUNC 0x004028d0 BEGIN
/* 4028D0-40298C 000BC */
void CBulanci::CBulanci_DestroyEmbedFields() { STUB_BODY(); }
// !FUNC 0x004028d0 END

// !FUNC 0x00402990 BEGIN
/* 402990-402A8E 000FE */
CDSPtrSlotVec* CBulanci::CBulanci_BuildBitmapCache(int param_1, int param_2, int* param_3) { STUB_BODY(); return 0; }
// !FUNC 0x00402990 END

// !FUNC 0x00402b00 BEGIN
/* 402B00-402B1E 0001E */
uchar CBulanci::CBulanci_DtorScalar(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00402b00 END

// !FUNC 0x00402b20 BEGIN
/* 402B20-402BBC 0009C */
uchar CBulanci::CBulanci_OnCreate(uint param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00402b20 END

// !FUNC 0x00402bc0 BEGIN
/* 402BC0-402C2D 0006D */
uchar CBulanci::CBulanci_ReleaseAudioBank(CDSPtrSlotVec* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00402bc0 END

// !FUNC 0x00402c30 BEGIN
/* 402C30-402DE3 001B3 */
uchar CBulanci::CBulanci_dtor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00402c30 END

// !FUNC 0x00402df0 BEGIN
/* 402DF0-402DF8 00008 */
uchar CBulanci::CBulanci_ChainDtorBody(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00402df0 END

// !FUNC 0x00402e00 BEGIN
/* 402E00-402E08 00008 */
uchar CBulanci::CBulanci_ReferencedDtorBody(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00402e00 END

// !FUNC 0x00402e10 BEGIN
/* 402E10-402E18 00008 */
uchar CBulanci::CBulanci_EventHandlerDtorBody(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00402e10 END

// !FUNC 0x004049c0 BEGIN
/* 4049C0-4049C8 00008 */
uchar CBulanci::CDSChain_AdjustThisOffset_ThisMinus0xc(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x004049c0 END

// !FUNC 0x004049d0 BEGIN
/* 4049D0-4049D8 00008 */
uchar CBulanci::CDSChain_AdjustThisOffset_ThisMinus14(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x004049d0 END



// !FUNC 0x004096d0 BEGIN
/* 4096D0-4097C5 000F5 */
void CBulanci::CScore_AllocStaticTextAt(CScoreItem* param_1, int* param_2, int* param_3, uint* param_4, char param_5, char param_6) { STUB_BODY(); }
// !FUNC 0x004096d0 END


// !FUNC 0x00409bc0 BEGIN
/* 409BC0-409CCC 0010C */
void CBulanci::CScore_RenderHighScoreRow(CScoreItem* param_1, int* param_2, int* param_3, char* param_4, char param_5) { STUB_BODY(); }
// !FUNC 0x00409bc0 END

// !FUNC 0x00409cd0 BEGIN
/* 409CD0-409F0D 0023D */
void CBulanci::SaveConfigToRegistry(CBulanciConfigStore* param_1) { STUB_BODY(); }
// !FUNC 0x00409cd0 END

// !FUNC 0x00409f0d BEGIN
/* 409F0D-409F1D 00010 */
uint CBulanci::Catch_00409f0d() { STUB_BODY(); return 0; }
// !FUNC 0x00409f0d END

// !FUNC 0x00409f60 BEGIN
/* 409F60-40A0A3 00143 */
void CBulanci::CBulanci_EnumerateLevelScripts(CDSChain_full* param_1, CDSStreamStorage* param_2) { STUB_BODY(); }
// !FUNC 0x00409f60 END

// !FUNC 0x0040a0b0 BEGIN
/* 40A0B0-40A28E 001DE */
void CBulanci::CBulanci_BuildLevelResourceTable(CDSChain_full* param_1) { STUB_BODY(); }
// !FUNC 0x0040a0b0 END

// !FUNC 0x0040a290 BEGIN
/* 40A290-40A374 000E4 */
void CBulanci::CBulanci_InstallFactoryDefaults() { STUB_BODY(); }
// !FUNC 0x0040a290 END


// !FUNC 0x0040abc0 BEGIN
/* 40ABC0-40ABC8 00008 */
uchar CBulanci::CLoadingLevel_SetProgress(uint param_1, uint param_2) { STUB_BODY(); return 0; }
// !FUNC 0x0040abc0 END


// !FUNC 0x00410e20 BEGIN
/* 410E20-411010 001F0 */
uchar CBulanci::CGameCounterCtor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00410e20 END



// !FUNC 0x00412680 BEGIN
/* 412680-4126D4 00054 */
int CBulanci::CGameGetPlayerScoreForMode(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00412680 END

// !FUNC 0x004126e0 BEGIN
/* 4126E0-412711 00031 */
int CBulanci::CGameGetPlayerScoreForRanking(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x004126e0 END

// !FUNC 0x00413940 BEGIN
/* 413940-4139A4 00064 */
uint CBulanci::CGame_FindLevelScoreInChain(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00413940 END


// !FUNC 0x0041408a BEGIN
/* 41408A-4140FA 00070 */
uchar CBulanci::Catch_0041408a() { STUB_BODY(); return 0; }
// !FUNC 0x0041408a END


// !FUNC 0x00416770 BEGIN
/* 416770-416773 00003 */
uchar CBulanci::CDSView_OnMouseStub() { STUB_BODY(); return 0; }
// !FUNC 0x00416770 END

// !FUNC 0x00416a70 BEGIN
/* 416A70-416A87 00017 */
uchar CBulanci::CBulanci_CopyNetSessionFields(uint param_1, CDSDirectPlay* param_2) { STUB_BODY(); return 0; }
// !FUNC 0x00416a70 END


// !FUNC 0x0041b390 BEGIN
/* 41B390-41B3AD 0001D */
uchar CBulanci::CBulanci_RegisterPlayerAndRespawn(CBulanek* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0041b390 END


// !FUNC 0x0041b821 BEGIN
/* 41B821-41B843 00022 */
uchar CBulanci::Catch_0041b821() { STUB_BODY(); return 0; }
// !FUNC 0x0041b821 END

// !FUNC 0x0041cfb0 BEGIN
/* 41CFB0-41D08D 000DD */
uchar CBulanci::CBulanci_AllocAnimFromSprite(uint* param_1, uint param_2, char param_3) { STUB_BODY(); return 0; }
// !FUNC 0x0041cfb0 END

// !FUNC 0x0041d2e0 BEGIN
/* 41D2E0-41D580 002A0 */
void CBulanci::CGaming_LoadLevelAssetAndMusic(uchar param_1) { STUB_BODY(); }
// !FUNC 0x0041d2e0 END

// !FUNC 0x0041d580 BEGIN
/* 41D580-41D59D 0001D */
uchar CBulanci::Catch_0041d580() { STUB_BODY(); return 0; }
// !FUNC 0x0041d580 END

// !FUNC 0x0041d59d BEGIN
/* 41D59D-41D5E2 00045 */
uint CBulanci::Catch_0041d59d() { STUB_BODY(); return 0; }
// !FUNC 0x0041d59d END


// !FUNC 0x00420455 BEGIN
/* 420455-420475 00020 */
uchar CBulanci::Catch_00420455() { STUB_BODY(); return 0; }
// !FUNC 0x00420455 END

// !FUNC 0x00422550 BEGIN
/* 422550-4225FC 000AC */
void* CBulanci::CDSAudioPlayer_CreateFromResource(uchar* param_1, uint param_2, int param_3, void* param_4, char param_5) { STUB_BODY(); return 0; }
// !FUNC 0x00422550 END

// !FUNC 0x00423ea0 BEGIN
/* 423EA0-423EEF 0004F */
uchar CBulanci::CRuch_EnableDisable(char param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00423ea0 END

// !FUNC 0x00423f70 BEGIN
/* 423F70-423F9C 0002C */
uchar CBulanci::CMenu_EnableAllRuch(char param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00423f70 END


// !FUNC 0x004252a0 BEGIN
/* 4252A0-4252E9 00049 */
void CBulanci::CMenu_LoadBackgroundMusic(uint param_1) { STUB_BODY(); }
// !FUNC 0x004252a0 END

// !FUNC 0x004252f0 BEGIN
/* 4252F0-425333 00043 */
uchar CBulanci::CMenu_SetDayNightBg(char param_1) { STUB_BODY(); return 0; }
// !FUNC 0x004252f0 END

// !FUNC 0x00425400 BEGIN
/* 425400-425447 00047 */
uchar CBulanci::CMenu_PollDayNight(char param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00425400 END


// !FUNC 0x00427100 BEGIN
/* 427100-42720C 0010C */
void CBulanci::CNumCounter_SetValue(uint param_1, char param_2) { STUB_BODY(); }
// !FUNC 0x00427100 END


// !FUNC 0x00427e30 BEGIN
/* 427E30-427F6D 0013D */
CShotCounter* CBulanci::CShotCounterCtor(int param_1, uint param_2) { STUB_BODY(); return 0; }
// !FUNC 0x00427e30 END

// !FUNC 0x00427f70 BEGIN
/* 427F70-4280E9 00179 */
uchar CBulanci::CNumCounterCtor(uint param_1, int param_2, uint param_3) { STUB_BODY(); return 0; }
// !FUNC 0x00427f70 END

// !FUNC 0x004280f0 BEGIN
/* 4280F0-428869 00779 */
uchar CBulanci::CPanelCtor(uint param_1) { STUB_BODY(); return 0; }
// !FUNC 0x004280f0 END

// !FUNC 0x00429990 BEGIN
/* 429990-429A3D 000AD */
uchar CBulanci::CDSApp_InitDirectDraw(uint param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00429990 END

// !FUNC 0x00429a40 BEGIN
/* 429A40-429A74 00034 */
uchar CBulanci::CDSApp_ReleaseBackBufferAndSurface(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00429a40 END

// !FUNC 0x00429a80 BEGIN
/* 429A80-429AE9 00069 */
uchar CBulanci::CDSApp_RefreshBlitDestRect(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00429a80 END

// !FUNC 0x00429af0 BEGIN
/* 429AF0-429B81 00091 */
int CBulanci::CDSApp_CreateDirectInputDevice(int param_1, int param_2, int param_3) { STUB_BODY(); return 0; }
// !FUNC 0x00429af0 END

// !FUNC 0x00429b90 BEGIN
/* 429B90-429BB0 00020 */
uchar CBulanci::CBulanci_ReleasePrimarySurface(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00429b90 END

// !FUNC 0x00429bb0 BEGIN
/* 429BB0-429BCB 0001B */
uchar CBulanci::CDSApp_OnDestroy(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00429bb0 END

// !FUNC 0x00429d00 BEGIN
/* 429D00-429D56 00056 */
void CBulanci::CDSApp_OnActivateApp(char param_1) { STUB_BODY(); }
// !FUNC 0x00429d00 END

// !FUNC 0x00429d60 BEGIN
/* 429D60-429D86 00026 */
ushort CBulanci::CDSApp_Run(void* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00429d60 END

// !FUNC 0x0042a000 BEGIN
/* 42A000-42A03C 0003C */
uint CBulanci::CDSView_OnKeyDown(char param_1, char param_2) { STUB_BODY(); return 0; }
// !FUNC 0x0042a000 END

// !FUNC 0x0042a1c0 BEGIN
/* 42A1C0-42A208 00048 */
uchar CBulanci::CBulanci_RebuildBackBufferSurface(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0042a1c0 END

// !FUNC 0x0042a330 BEGIN
/* 42A330-42A4F5 001C5 */
uchar CBulanci::CBulanci_ResizeClientAndDisplayMode(int* param_1, int param_2, int param_3, int* param_4) { STUB_BODY(); return 0; }
// !FUNC 0x0042a330 END

// !FUNC 0x0042a500 BEGIN
/* 42A500-42A54E 0004E */
uchar CBulanci::CDSApp_SetWindowed(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0042a500 END

// !FUNC 0x0042a5c0 BEGIN
/* 42A5C0-42A65D 0009D */
uchar CBulanci::CDSApp_MouseQueue(ushort param_1, ushort param_2, uint param_3) { STUB_BODY(); return 0; }
// !FUNC 0x0042a5c0 END

// !FUNC 0x0042a660 BEGIN
/* 42A660-42A89E 0023E */
uint CBulanci::CDSApp_WndProcDispatch(uint param_1, ushort param_2, uint param_3) { STUB_BODY(); return 0; }
// !FUNC 0x0042a660 END


// !FUNC 0x0042b39b BEGIN
/* 42B39B-42B3AB 00010 */
uchar* CBulanci::Catch_0042b39b() { STUB_BODY(); return 0; }
// !FUNC 0x0042b39b END

// !FUNC 0x0042b3ae BEGIN
/* 42B3AE-42B3C4 00016 */
uchar CBulanci::CDSApp_ctor_UnwindEpilogue() { STUB_BODY(); return 0; }
// !FUNC 0x0042b3ae END

// !FUNC 0x0042b8c0 BEGIN
/* 42B8C0-42B8D4 00014 */
uchar CBulanci::CBulanci_BlitAnimFrameToView(int* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0042b8c0 END

// !FUNC 0x0042bd70 BEGIN
/* 42BD70-42BD9A 0002A */
uchar CBulanci::CDSView_Invalidate(int* param_1, char param_2) { STUB_BODY(); return 0; }
// !FUNC 0x0042bd70 END

// !FUNC 0x0042be90 BEGIN
/* 42BE90-42BEAB 0001B */
uchar CBulanci::CBulanci_PollEventsAndRunFrame(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0042be90 END


// !FUNC 0x0042c0e0 BEGIN
/* 42C0E0-42C0FB 0001B */
uint CBulanci::CDSView_OnKeyUp(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0042c0e0 END

// !FUNC 0x0042c100 BEGIN
/* 42C100-42C11B 0001B */
uint CBulanci::CDSView_OnChar(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0042c100 END

// !FUNC 0x0042c2e0 BEGIN
/* 42C2E0-42C318 00038 */
int CBulanci::CDSView_GetDataSize(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0042c2e0 END

// !FUNC 0x0042c320 BEGIN
/* 42C320-42C364 00044 */
void CBulanci::CDSView_SaveData(int param_1) { STUB_BODY(); }
// !FUNC 0x0042c320 END

// !FUNC 0x0042c370 BEGIN
/* 42C370-42C3B4 00044 */
void CBulanci::CDSView_LoadData(int param_1) { STUB_BODY(); }
// !FUNC 0x0042c370 END

// !FUNC 0x0042c3e0 BEGIN
/* 42C3E0-42C426 00046 */
uint CBulanci::CDSView_IsModalDoneRecursive(uint param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0042c3e0 END



// !FUNC 0x0042c540 BEGIN
/* 42C540-42C57B 0003B */
uchar CBulanci::CDSView_AdjustAnchoredEdge(int* param_1, int param_2, int param_3) { STUB_BODY(); return 0; }
// !FUNC 0x0042c540 END





// !FUNC 0x0042d310 BEGIN
/* 42D310-42D329 00019 */
uint CBulanci::CBulanci_NormalizePathForExistenceCheck(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0042d310 END

// !FUNC 0x0042d330 BEGIN
/* 42D330-42D34B 0001B */
uint CBulanci::CBulanci_GetPathSuffixCompareIndex(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0042d330 END

// !FUNC 0x0042d3f0 BEGIN
/* 42D3F0-42D43F 0004F */
int CBulanci::CDsString_CompareHandles(void* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0042d3f0 END

// !FUNC 0x0042d510 BEGIN
/* 42D510-42D593 00083 */
uchar CBulanci::CDsStringAssignFromLiteral(short* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0042d510 END

// !FUNC 0x0042d7b0 BEGIN
/* 42D7B0-42D7E9 00039 */
int CBulanci::CDsString_FindLastWideChar(short param_1, int param_2) { STUB_BODY(); return 0; }
// !FUNC 0x0042d7b0 END

// !FUNC 0x0042d7f0 BEGIN
/* 42D7F0-42D84C 0005C */
uint* CBulanci::CDsString_SubstringWide(uint* param_1, int param_2, int param_3) { STUB_BODY(); return 0; }
// !FUNC 0x0042d7f0 END

// !FUNC 0x0042d8c0 BEGIN
/* 42D8C0-42D967 000A7 */
CDSFileStream* CBulanci::CBulanci_CreateCDSFileStream(void* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0042d8c0 END

// !FUNC 0x0042d970 BEGIN
/* 42D970-42DAA3 00133 */
uchar CBulanci::CBulanci_AssignTempPathWithTrailingBackslash(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0042d970 END

// !FUNC 0x0042dab0 BEGIN
/* 42DAB0-42DB5F 000AF */
uchar CBulanci::CDsString_AssignFromMultiByte(int param_1, int param_2) { STUB_BODY(); return 0; }
// !FUNC 0x0042dab0 END

// !FUNC 0x0042dc30 BEGIN
/* 42DC30-42DC4C 0001C */
int* CBulanci::CBulanci_WideStringToLowerInPlace(int* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0042dc30 END

// !FUNC 0x0042dc70 BEGIN
/* 42DC70-42DEB1 00241 */
uchar CBulanci::CDsString_SplitPathBackslashDot(uchar param_1, void* param_2, int* param_3) { STUB_BODY(); return 0; }
// !FUNC 0x0042dc70 END

// !FUNC 0x0042dec0 BEGIN
/* 42DEC0-42DFBE 000FE */
uchar CBulanci::CBulanci_SplitPathDirectoryAndBase(int* param_1, void* param_2) { STUB_BODY(); return 0; }
// !FUNC 0x0042dec0 END

// !FUNC 0x0042dfc0 BEGIN
/* 42DFC0-42E0D1 00111 */
void* CBulanci::CBulanci_JoinPathDirectoryAndBase(short* param_1, short* param_2) { STUB_BODY(); return 0; }
// !FUNC 0x0042dfc0 END

// !FUNC 0x0042e0e0 BEGIN
/* 42E0E0-42E136 00056 */
int* CBulanci::CBulanci_GetPathBasename(int* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0042e0e0 END

// !FUNC 0x0042e230 BEGIN
/* 42E230-42E2E8 000B8 */
void* CBulanci::CBulanci_FormatPathPair(short* param_1, short* param_2) { STUB_BODY(); return 0; }
// !FUNC 0x0042e230 END

// !FUNC 0x0042e2f0 BEGIN
/* 42E2F0-42E3FE 0010E */
uchar CBulanci::CDsString_ReadNarrowLengthPrefixedFromStream(IDSStream* stream) { STUB_BODY(); return 0; }
// !FUNC 0x0042e2f0 END

// !FUNC 0x0042e400 BEGIN
/* 42E400-42E4D4 000D4 */
uchar CBulanci::CDsString_WriteNarrowLengthPrefixedToStream(int* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0042e400 END

// !FUNC 0x0042e6c0 BEGIN
/* 42E6C0-42E729 00069 */
uchar CBulanci::PackTimeToDword(uint* param_1, uint param_2, uint param_3, uint param_4) { STUB_BODY(); return 0; }
// !FUNC 0x0042e6c0 END

// !FUNC 0x0042e730 BEGIN
/* 42E730-42E76A 0003A */
int CBulanci::CBulanci_PackedTimeToMs(int* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0042e730 END

// !FUNC 0x0042e850 BEGIN
/* 42E850-42E878 00028 */
uchar CBulanci::CBulanci_PackTimeDwordFromSystemTime(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0042e850 END

// !FUNC 0x0042e880 BEGIN
/* 42E880-42E8A2 00022 */
uchar CBulanci::CBulanci_SetDateFromShortFields(ushort* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0042e880 END

// !FUNC 0x0042e8b0 BEGIN
/* 42E8B0-42E8E3 00033 */
uchar CBulanci::BuildLocalDateTime(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0042e8b0 END

// !FUNC 0x0042ea20 BEGIN
/* 42EA20-42EA36 00016 */
uchar CBulanci::InitializeClassIdLookup(void* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0042ea20 END

// !FUNC 0x0042f3e0 BEGIN
/* 42F3E0-42F404 00024 */
uint CBulanci::CDSEventHandler_EnqueueEvent(uint* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0042f3e0 END

// !FUNC 0x0042f4b0 BEGIN
/* 42F4B0-42F522 00072 */
uchar CBulanci::CBulanci_AssignResourceIndexSlot(int param_1, uint param_2, uint param_3, uint param_4) { STUB_BODY(); return 0; }
// !FUNC 0x0042f4b0 END





// !FUNC 0x004332d0 BEGIN
/* 4332D0-433320 00050 */
void CBulanci::CDSRect_ClampToBounds(int* param_1, int* param_2) { STUB_BODY(); }
// !FUNC 0x004332d0 END

// !FUNC 0x00433320 BEGIN
/* 433320-4333DA 000BA */
uchar CBulanci::CBulanci_OpenFindFirst(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00433320 END


// !FUNC 0x0043420c BEGIN
/* 43420C-434220 00014 */
uchar CBulanci::Catch_0043420c() { STUB_BODY(); return 0; }
// !FUNC 0x0043420c END

// !FUNC 0x004356e0 BEGIN
/* 4356E0-43595E 0027E */
void CBulanci::CDSGZipStream_Open(int* param_1, int param_2) { STUB_BODY(); }
// !FUNC 0x004356e0 END

// !FUNC 0x00435960 BEGIN
/* 435960-4359F3 00093 */
CDSGZipStream* CBulanci::CDSGZipStream_Ctor(IDSStream* stream, uint mode) { STUB_BODY(); return 0; }
// !FUNC 0x00435960 END

// !FUNC 0x004359f3 BEGIN
/* 4359F3-435A1F 0002C */
uchar CBulanci::Catch_004359f3() { STUB_BODY(); return 0; }
// !FUNC 0x004359f3 END

// !FUNC 0x00437e20 BEGIN
/* 437E20-437ECF 000AF */
uchar CBulanci::RegOpenKey(int param_1, int param_2, uchar* param_3) { STUB_BODY(); return 0; }
// !FUNC 0x00437e20 END

// !FUNC 0x00437f40 BEGIN
/* 437F40-437FA2 00062 */
uint CBulanci::RegQueryDword(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00437f40 END

// !FUNC 0x00437fe0 BEGIN
/* 437FE0-4380C0 000E0 */
uchar CBulanci::RegWriteBinaryStream(uint param_1, int* param_2) { STUB_BODY(); return 0; }
// !FUNC 0x00437fe0 END

// !FUNC 0x00438160 BEGIN
/* 438160-4382BA 0015A */
uchar CBulanci::RegQueryBinaryStream(short* name, IDSStream* stream) { STUB_BODY(); return 0; }
// !FUNC 0x00438160 END


// !FUNC 0x00438f80 BEGIN
/* 438F80-438F83 00003 */
uchar CBulanci::CDSView_EmptyHook27() { STUB_BODY(); return 0; }
// !FUNC 0x00438f80 END


// !FUNC 0x00446550 BEGIN
/* 446550-4465A6 00056 */
uchar CBulanci::InitAlphaBlendLut() { STUB_BODY(); return 0; }
// !FUNC 0x00446550 END


// !FUNC 0x004482f0 BEGIN
/* 4482F0-448318 00028 */
uchar CBulanci::swap() { STUB_BODY(); return 0; }
// !FUNC 0x004482f0 END

// !FUNC 0x00448320 BEGIN
/* 448320-4483A7 00087 */
uchar CBulanci::shortsort(uchar* param_1, uchar* param_2, int param_3, uchar* param_4) { STUB_BODY(); return 0; }
// !FUNC 0x00448320 END

// !FUNC 0x004483b0 BEGIN
/* 4483B0-448657 002A7 */
void CBulanci::_qsort(void* param_1, size_t param_2, size_t param_3, _PtFuncCompare* param_4) { STUB_BODY(); }
// !FUNC 0x004483b0 END

// !FUNC 0x0044877d BEGIN
/* 44877D-4487AD 00030 */
wchar_t* CBulanci::_wcsrchr(wchar_t* param_1, wchar_t param_2) { STUB_BODY(); return 0; }
// !FUNC 0x0044877d END



// !FUNC 0x0040a440 BEGIN
void CBulanci::CDSChain_LoadConfigFromRegistry() {
	CDSChain_full& config = *reinterpret_cast<CDSChain_full*>(this);
	const uchar signature = 0xb4;
	try {
		BulanciRegistry::Key key;
		BulanciRegistry::MemoryStream memory;
		reinterpret_cast<CBulanci*>(&key)->RegQueryBinaryStream(
		    *reinterpret_cast<short**>(&PTR_u_Config_004ae5e8), memory.stream());
		BulanciRegistry::GZipStream gzip(memory.stream());
		gzip.read(&config.signature, 1);
		if (config.signature != signature)
			CDSSimpleException::CDSSimpleException_Throw(9, 0xb);

		uchar count;
		gzip.read(&count, 1);
		while (count--) {
			uchar* profile = static_cast<uchar*>(_Globals::OperatorNewWithBadAlloc(6));
			gzip.read(profile, 6);
			reinterpret_cast<_Globals*>(&config.profiles)->CIntListInsertSortedOrAppend(
			    reinterpret_cast<int>(profile), 0, 1);
		}

		for (uint i = 0; i < 6; ++i) {
			CDSChain_full::Binding& binding = config.bindings[i];
			gzip.read(&binding.primary, 1);
			gzip.read(&binding.secondary, 1);
			binding.label.CDsString_ReadNarrowLengthPrefixedFromStream(gzip.stream());
		}

		gzip.read(&config.options, sizeof(config.options));
		gzip.read(config.optionBlock, sizeof(config.optionBlock));
		gzip.read(&config.panBinding, sizeof(config.panBinding));
		gzip.read(&config.reservedAudio[0], sizeof(int));
		gzip.read(&config.reservedAudio[1], sizeof(int));
		config.configTail.CDsString_ReadNarrowLengthPrefixedFromStream(gzip.stream());
		config.hydrated = 1;
		config.chain.vtable->load(&config.chain, gzip.stream());
		config.signature = signature;
		config.committed = 1;
	} catch (CDSException* error) {
		reinterpret_cast<CDSObject::VirtualBase*>(error)->ReleaseObject();
		CBulanci_InstallFactoryDefaults();
		config.hydrated = 1;
	}
	_Globals::CDSAudio_SetPanPreview(config.panBinding);
}
// !FUNC 0x0040a440 END

// !FUNC 0x0042a210 BEGIN
/* 42A210-42A324 00114 */
void CBulanci::CDSApp_OnCreate() { STUB_BODY(); }
// !FUNC 0x0042a210 END

// !FUNC 0x0042a550 BEGIN
/* 42A550-42A58D 0003D */
uint CBulanci::CBulanci_HandleDirtyRectBitBltHresult(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0042a550 END

