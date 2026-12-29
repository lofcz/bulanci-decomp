#include "CBulanci.h"

// !PROLOGUE BEGIN
#include "_Globals.h"
#include "CDSEasyMemStream.h"
#include "CDSGZipStream.h"
#include "CDSSimpleException.h"
#include "CDSException.h"
#include "CDSHeapBuffer.h"
#include "CDSRegKeyException.h"
#include "IDSStream.h"
#include "CDSFlxFile.h"
#include "CDSWav.h"
#include <string.h>
#include "CDSScript.h"
#include "CDSApiException.h"
#include "CMsgDialog.h"
#include "CScore.h"
#include "CDSAudioPlayer.h"
#include "CDSStrmResInfo.h"
extern "C" void __cdecl qsort(void*, size_t, size_t, int (__cdecl *)(const void*, const void*));

extern "C" __declspec(dllimport) DWORD __stdcall GetModuleFileNameW(HMODULE, wchar_t*, DWORD);

extern uchar defaultProfiles[4][6];
extern uchar defaultPrimary[6], defaultSecondary[6];
extern const wchar_t* defaultLabels[6];
extern const wchar_t defaultLevel[];

extern "C" __declspec(dllimport) wchar_t* __stdcall GetCommandLineW();

extern "C" __declspec(dllimport) HANDLE __stdcall FindFirstFileW(const wchar_t*, WIN32_FIND_DATAW*);
extern "C" __declspec(dllimport) BOOL __stdcall FindClose(HANDLE handle);
const HANDLE INVALID_HANDLE_VALUE = reinterpret_cast<HANDLE>(-1);

extern "C" __declspec(dllimport) long __stdcall RegOpenKeyExW(uint root, const wchar_t* subkey, DWORD options, uint access, uint* handle);
extern "C" __declspec(dllimport) long __stdcall RegSetValueExW(uint handle, const wchar_t* name, DWORD reserved, DWORD type, const BYTE* data, DWORD size);

extern "C" __declspec(dllimport) long __stdcall RegQueryValueExW(uint, const wchar_t*, DWORD*, DWORD*, BYTE*, DWORD*);
extern "C" __declspec(dllimport) long __stdcall RegCreateKeyExW(uint, const wchar_t*, DWORD, wchar_t*, DWORD, uint, void*, uint*, DWORD*);
extern "C" __declspec(dllimport) long __stdcall RegCloseKey(uint handle);

// !PROLOGUE END

// !FUNC 0x004013b0 BEGIN
/* 4013B0-401442 00092 */
CDSFileFind::CDSFileFind(CDsString pattern)
    : handle(INVALID_HANDLE_VALUE) {
    FindFirst(pattern);
}
// !FUNC 0x004013b0 END

// !FUNC 0x004014b0 BEGIN
/* 4014B0-401516 00066 */
CDsString CDSFileFind::GetPath() const {
    CDsString path;
    const wchar_t* base = directory.Data();
    if (!base)
        base = *reinterpret_cast<const wchar_t**>(&PTR_DAT_004ae004);
    path.SetPath(base, data.cFileName);
    return path;
}
// !FUNC 0x004014b0 END

// !FUNC 0x00401970 BEGIN
/* 401970-401A02 00092 */
void CBulanci::SetCommandLine(const wchar_t*) {
    commandLine.Assign(GetCommandLineW());
    int quote = commandLine.FindLast(L'"', -1);
    if (quote > 0)
        commandLine = commandLine.Substring(quote + 2, -1);
}
// !FUNC 0x00401970 END

// !FUNC 0x00401be0 BEGIN
/* 401BE0-401CF4 00114 */
bool CBulanci::StartGameAndShowPostMatchScore() {
    bool cancelled = false;
    try {
        game.CGame_StartGame();
    } catch (CDSException* error) {
        cancelled = HandleException(error) == 20;
    }
    if (!cancelled) {
        CScore score(&game);
        if (score.CDSView_DoModal(this) == 0x8004)
            _Globals::CDSView_PostMessage_NullSafe(static_cast<IDSEventHandler*>(DAT_004b3b8c), 0x100, 0x8004, 0, 0);
        const uchar* lobby = game.LobbySettings();
        if (!lobby[0] && lobby[1] == lobby[2])
            showScore = true;
    }
    return !cancelled;
}
// !FUNC 0x00401be0 END

// !FUNC 0x00401d80 BEGIN
/* 401D80-40214F 003CF */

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
CBulanci::CBulanci()
    : CDSApp(L"Bulanci", *reinterpret_cast<const wchar_t**>(&PTR_u_Software_SleepTeam_Bulanci_0047f66c_004ae000)) {
    options |= 0x10;
    menu = 0;
    cursor = 0;
    bounds = CDSRect(0, 0, 800, 600);
    showScore = false;
    ClassRegEntry::InitializeClassIdLookup(reinterpret_cast<ClassRegEntry*>(&DAT_004b7d80));
    ClassRegEntry::InitializeClassIdLookup(reinterpret_cast<ClassRegEntry*>(&DAT_004b7e08));
    ClassRegEntry::InitializeClassIdLookup(reinterpret_cast<ClassRegEntry*>(&DAT_004b7dc4));
    ClassRegEntry::InitializeClassIdLookup(reinterpret_cast<ClassRegEntry*>(&DAT_004b7e4c));
    ClassRegEntry::InitializeClassIdLookup(reinterpret_cast<ClassRegEntry*>(&DAT_004b3ae0));
    ClassRegEntry::InitializeClassIdLookup(reinterpret_cast<ClassRegEntry*>(&DAT_004b3a64));
    ClassRegEntry::InitializeClassIdLookup(reinterpret_cast<ClassRegEntry*>(&DAT_004b3488));
    ClassRegEntry::InitializeClassIdLookup(reinterpret_cast<ClassRegEntry*>(&DAT_004b3450));
    ClassRegEntry::InitializeClassIdLookup(reinterpret_cast<ClassRegEntry*>(&DAT_004b38e8));
    ClassRegEntry::InitializeClassIdLookup(reinterpret_cast<ClassRegEntry*>(&DAT_004b3894));
}
// !FUNC 0x004026f0 END

// !FUNC 0x00402830 BEGIN
/* 402830-402836 00006 */
char** CBulanci::GetObjectClassTable() {
    return reinterpret_cast<char**>(&DAT_004b3300);
}
// !FUNC 0x00402830 END

// !FUNC 0x00402840 BEGIN
/* 402840-402849 00009 */
uint CBulanci::GetCursor(const int*) {
    return cursor;
}
// !FUNC 0x00402840 END

// !FUNC 0x00402850 BEGIN
/* 402850-402858 00008 */

// !FUNC 0x00402850 END

// !FUNC 0x00402860 BEGIN
/* 402860-402868 00008 */

// !FUNC 0x00402860 END

// !FUNC 0x00402870 BEGIN
/* 402870-402878 00008 */

// !FUNC 0x00402870 END

// !FUNC 0x00402880 BEGIN
/* 402880-402886 00006 */
uchar* CBulanci::GetEventHandlerTypeInfo() {
    return &DAT_004b7c38;
}
// !FUNC 0x00402880 END

// !FUNC 0x00402890 BEGIN
/* 402890-402896 00006 */
uchar* CBulanci::GetUserDataTypeInfo() {
    return &DAT_004b7c50;
}
// !FUNC 0x00402890 END

// !FUNC 0x004028d0 BEGIN
/* 4028D0-40298C 000BC */
CBulanci::~CBulanci() {
}
// !FUNC 0x004028d0 END

// !FUNC 0x00402990 BEGIN
/* 402990-402A8E 000FE */
CDSPtrSlotVec* CBulanci::BuildResourceBank(const uint* keys, int count, IDSStorage* storage) {
    if (!storage)
        storage = resources;
    CDSPtrSlotVec* bank = new CDSPtrSlotVec(count);
    memset(bank->entries, 0, count * sizeof(void*));
    resourceBanks.Insert(bank, 0, true);
    while (count) {
        CDSRegisteredObject* resource = storage->GetResource(keys[--count], 0);
        IDSAudioSource* audio = static_cast<IDSAudioSource*>(resource->TryCast(15));
        if (audio)
            audio->GetSourceInfo();
        IDSVideoSource* video = static_cast<IDSVideoSource*>(resource->TryCast(14));
        if (video)
            video->CloseStream();
        bank->entries[count] = resource;
    }
    return bank;
}
// !FUNC 0x00402990 END

// !FUNC 0x00402a90 BEGIN
/* 402A90-402AF7 00067 */
void* __cdecl CBulanci::CreateObject() {
    return new CBulanci;
}
// !FUNC 0x00402a90 END

// !FUNC 0x00402b00 BEGIN
/* 402B00-402B1E 0001E */

// !FUNC 0x00402b00 END

// !FUNC 0x00402b20 BEGIN
/* 402B20-402BBC 0009C */
uchar CBulanci::CBulanci_OnCreate(uint param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00402b20 END

// !FUNC 0x00402bc0 BEGIN
/* 402BC0-402C2D 0006D */
void CBulanci::ReleaseResourceBank(CDSPtrSlotVec* bank) {
    for (uint remaining = bank->count; remaining; ) {
        CDSObject::VirtualBase* resource = static_cast<CDSObject::VirtualBase*>(bank->entries[--remaining]);
        if (resource)
            resource->ReleaseObject();
    }
    int index = resourceBanks.IndexOf(bank);
    if (index >= 0)
        resourceBanks.RemoveRange(index, 1);
    delete bank;
}
// !FUNC 0x00402bc0 END

// !FUNC 0x00402c30 BEGIN
/* 402C30-402DE3 001B3 */

// !FUNC 0x00402c30 END

// !FUNC 0x00402df0 BEGIN
/* 402DF0-402DF8 00008 */

// !FUNC 0x00402df0 END

// !FUNC 0x00402e00 BEGIN
/* 402E00-402E08 00008 */

// !FUNC 0x00402e00 END

// !FUNC 0x00402e10 BEGIN
/* 402E10-402E18 00008 */

// !FUNC 0x00402e10 END

// !FUNC 0x004049c0 BEGIN
/* 4049C0-4049C8 00008 */

// !FUNC 0x004049c0 END

// !FUNC 0x004049d0 BEGIN
/* 4049D0-4049D8 00008 */

// !FUNC 0x004049d0 END

// !FUNC 0x00409cd0 BEGIN
/* 409CD0-409F1D 0024D */
void CBulanciConfigStore::SaveConfigToRegistry() {
    try {
        CDSEasyMemStream memory(0x1000, 0x800);
        CDSGZipStream gzip(&memory, true);
        gzip.WriteBytes(&signature, 1);
        uchar count = static_cast<uchar>(ProfileCount());
        gzip.WriteBytes(&count, 1);
        for (uchar i = 0; i < count; ++i)
            gzip.WriteBytes(ProfileAt(i), sizeof(ControlProfile));
        for (uint i = 0; i < 6; ++i) {
            gzip.WriteBytes(&bindings[i].primary, 1);
            gzip.WriteBytes(&bindings[i].secondary, 1);
            CDsString(bindings[i].label).Write(&gzip);
        }
        gzip.WriteBytes(&options, sizeof(options));
        gzip.WriteBytes(&optionBlock, sizeof(optionBlock));
        gzip.WriteBytes(&panBinding, sizeof(panBinding));
        gzip.WriteBytes(&reservedAudio[0], sizeof(int));
        gzip.WriteBytes(&reservedAudio[1], sizeof(int));
        CDsString(configTail).WriteNarrow(&gzip);
        chain.Serialize(&gzip);
        gzip.CloseInt();
        gzip.flags = IDSStream::Closed;

        BulanciRegistry::Key key(0x80000002, *reinterpret_cast<const wchar_t**>(&PTR_u_Software_SleepTeam_Bulanci_0047f66c_004ae000), 0xf003f);
        key.WriteBinary(*reinterpret_cast<const wchar_t**>(&PTR_u_Config_004ae5e8), &memory);
    } catch (CDSException* error) {
        error->objectVtable->release(error);
    }
}
// !FUNC 0x00409cd0 END

// !FUNC 0x00409f60 BEGIN
/* 409F60-40A0A3 00143 */
void CBulanciConfigStore::EnumerateLevelScripts(IDSStorage* storage) {
    for (int count = storage->GetCount(); count; ) {
        CDSStrmResInfo* info = storage->GetEntry(--count);
        if (info->classId == 2026) {
            uint key = info->resourceKey;
            CDSStreamReference<CDSScript> script(reinterpret_cast<CDSScript*>(storage->GetResource(key, 0)));
            int argument = 1;
            script->CallExport(0, 1, &argument);
            Level* level = new Level;
            level->key = info->resourceKey;
            level->title.Assign(reinterpret_cast<const wchar_t*>(script->GetGlobalVar(0)));
            level->sortOrder = script->GetGlobalVar(1);
            level->name.Assign(reinterpret_cast<const wchar_t*>(script->GetGlobalVar(2)));
            level->storage.Reset(storage);
            _Globals::CDSObject_AddRef(storage);
            levels.Insert(level, 0, true);
        }
    }
}
// !FUNC 0x00409f60 END

// !FUNC 0x0040a0b0 BEGIN
/* 40A0B0-40A28E 001DE */
void CBulanciConfigStore::BuildLevelResourceTable() {
    ClearLevels();
    EnumerateLevelScripts(static_cast<CDSApp*>(DAT_004b3b88)->resources);
    wchar_t filename[4096];
    filename[0] = 0;
    if (!GetModuleFileNameW(0, filename, 4096))
        CDSApiException::CDSApiException_ThrowFromGetLastError();
    wchar_t* separator = wcsrchr(filename, L'\\');
    if (!separator)
        CDSApiException::CDSApiException_ThrowFromWin32(10);
    *separator = 0;
    CDsString pattern;
    pattern.Format(L"%s\\*.eap", filename);
    CDSFileFind files(pattern);
    while (files.Found()) {
        CDSStreamReference<IDSStorage> pack(static_cast<CBulanci*>(DAT_004b3b88)->OpenPackStream(files.GetPath(), false, false));
        if (pack)
            EnumerateLevelScripts(pack);
        files.Next();
    }
    if (levels.size > 1)
        qsort(levels.entries, levels.size, sizeof(void*), CompareLevels);
}
// !FUNC 0x0040a0b0 END

// !FUNC 0x0040a290 BEGIN
/* 40A290-40A374 000E4 */
void CBulanciConfigStore::InstallFactoryDefaults() {
    ClearProfiles();
    signature = 0xb4;
    for (int i = 0; i < 4; ++i) {
        ControlProfile* profile = new ControlProfile;
        for (int key = 0; key < 6; ++key)
            profile->keys[key] = defaultProfiles[i][key];
        profiles.Insert(profile, 0, true);
    }
    for (int i = 0; i < 6; ++i) {
        bindings[i].primary = defaultPrimary[i];
        bindings[i].secondary = defaultSecondary[i];
        bindings[i].label.Assign(defaultLabels[i]);
    }
    options[1] = 2;
    options[2] = 2;
    options[3] = 0;
    options[0] = 0;
    optionBlock.flags[0] = 1;
    optionBlock.flags[1] = 1;
    optionBlock.limits[0] = 30;
    optionBlock.limits[1] = 180;
    optionBlock.limits[2] = 30;
    configTail.Assign(defaultLevel);
    panBinding = 0;
    reservedAudio[0] = 0;
    reservedAudio[1] = 0;
    committed = 1;
}
// !FUNC 0x0040a290 END

// !FUNC 0x0040abc0 BEGIN
/* 40ABC0-40ABC8 00008 */
uchar CBulanci::CLoadingLevel_SetProgress(uint param_1, uint param_2) { STUB_BODY(); return 0; }
// !FUNC 0x0040abc0 END

// !FUNC 0x00410e20 BEGIN
/* 410E20-411010 001F0 */
uchar CBulanci::CGameCounterCtor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00410e20 END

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
CDSAudioPlayer* CBulanci::CreateAudioPlayerFromResource(uint channel, uint key, uint position, IDSEventHandler* receiver, bool loop) {
    CDSRegisteredObject* resource = static_cast<CBulanci*>(DAT_004b3b88)->game.GetResource(key);
    CDSAudioSourceRef audio(resource);
    audio.source->GetSourceInfo();
    return CDSAudioPlayer::Create(channel, audio.source, position, receiver, loop);
}
// !FUNC 0x00422550 END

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

// !FUNC 0x00427e30 BEGIN
/* 427E30-427F6D 0013D */
CShotCounter* CBulanci::CShotCounterCtor(int param_1, uint param_2) { STUB_BODY(); return 0; }
// !FUNC 0x00427e30 END

// !FUNC 0x004280f0 BEGIN
/* 4280F0-428869 00779 */
uchar CBulanci::CPanelCtor(uint param_1) { STUB_BODY(); return 0; }
// !FUNC 0x004280f0 END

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

// !FUNC 0x0042c540 BEGIN
/* 42C540-42C57B 0003B */
uchar CBulanci::CDSView_AdjustAnchoredEdge(int* param_1, int param_2, int param_3) { STUB_BODY(); return 0; }
// !FUNC 0x0042c540 END

// !FUNC 0x004332d0 BEGIN
/* 4332D0-433320 00050 */
void CBulanci::CDSRect_ClampToBounds(int* param_1, int* param_2) { STUB_BODY(); }
// !FUNC 0x004332d0 END

// !FUNC 0x00433320 BEGIN
/* 433320-4333DA 000BA */
void CDSFileFind::FindFirst(CDsString pattern) {
    Close();
    const wchar_t* name = pattern.Data();
    if (!name)
        name = *reinterpret_cast<const wchar_t**>(&PTR_DAT_004afe4c);
    handle = FindFirstFileW(name, &data);
    found = handle != INVALID_HANDLE_VALUE;
    if (found)
        directory = pattern.GetDirectory();
}
// !FUNC 0x00433320 END

// !FUNC 0x00437e20 BEGIN
/* 437E20-437ECF 000AF */
void BulanciRegistry::Key::Open(uint root, CDsString subkey, uint access) {
    const wchar_t* name = subkey.Data();
    if (!name)
        name = *reinterpret_cast<const wchar_t**>(&PTR_DAT_004b00c8);
    long result = RegOpenKeyExW(root, name, 0, access, &handle);
    if (result) {
        handle = 0;
        CDSRegKeyException::ThrowFromWin32(result, subkey);
    }
    path = subkey;
}
// !FUNC 0x00437e20 END

// !FUNC 0x00437f40 BEGIN
/* 437F40-437FA2 00062 */
uint BulanciRegistry::Key::ReadDword(const wchar_t* name) {
    DWORD value, type;
    DWORD size = sizeof(value);
    long result = RegQueryValueExW(handle, name, 0, &type, reinterpret_cast<BYTE*>(&value), &size);
    if (result)
        ThrowRegKeyException(result, name);
    if (type != 4 && type != 5)
        ThrowRegKeyException(1012, name);
    return value;
}
// !FUNC 0x00437f40 END

// !FUNC 0x00437fe0 BEGIN
/* 437FE0-4380C0 000E0 */
void BulanciRegistry::Key::WriteBinary(const wchar_t* name, IDSStream* stream) {
    longlong position = stream->TellPosition();
    stream->Seek(0, 0);
    uint length = static_cast<uint>(stream->GetSize());
    CDSHeapBuffer bytes(length);
    stream->ReadBytes(bytes.get(), length);
    stream->Seek(position, 0);
    const DWORD binary = 3;
    long error = RegSetValueExW(handle, name, 0, binary, bytes.get(), length);
    if (error)
        ThrowRegKeyException(error, name);
}
// !FUNC 0x00437fe0 END

// !FUNC 0x00438160 BEGIN
/* 438160-4382BA 0015A */
void BulanciRegistry::Key::ReadBinary(const wchar_t* name, IDSStream* stream) {
    stream->SetSize(0);
    BYTE buffer[2048];
    DWORD size = sizeof(buffer);
    DWORD type;
    CDSHeapBuffer overflow;
    long error = RegQueryValueExW(handle, name, 0, &type, buffer, &size);
    if (error == 234) {
        overflow.allocate(size);
        error = RegQueryValueExW(handle, name, 0, &type, overflow.get(), &size);
    }
    if (error)
        ThrowRegKeyException(error, name);
    if (type != 3)
        ThrowRegKeyException(1012, name);
    if (overflow.get())
        stream->WriteBytes(overflow.get(), size);
    else
        stream->WriteBytes(buffer, size);
    stream->Seek(0, 0);
}
// !FUNC 0x00438160 END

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
/* 40A440-40A671 00231 */
void CBulanciConfigStore::LoadConfigFromRegistry() {
	const uchar expectedSignature = 0xb4;
	try {
		BulanciRegistry::Key key(0x80000002, *reinterpret_cast<const wchar_t**>(&PTR_u_Software_SleepTeam_Bulanci_0047f66c_004ae000), 0xf003f);
		CDSEasyMemStream memory(0x1000, 0x800);
		key.ReadBinary(
		    *reinterpret_cast<const wchar_t**>(&PTR_u_Config_004ae5e8), &memory);
		CDSGZipStream gzip(&memory, false);
		gzip.ReadBytes(&signature, 1);
		if (signature != expectedSignature)
			CDSSimpleException::CDSSimpleException_Throw(9, 0xb);

		uchar count;
		gzip.ReadBytes(&count, 1);
		while (count--) {
			ControlProfile* profile = new ControlProfile;
			gzip.ReadBytes(profile, sizeof(ControlProfile));
			profiles.Insert(profile, 0, true);
		}

		for (uint i = 0; i < 6; ++i) {
			gzip.ReadBytes(&bindings[i].primary, 1);
			gzip.ReadBytes(&bindings[i].secondary, 1);
			bindings[i].label.ReadNarrow(&gzip);
		}

		gzip.ReadBytes(&options, sizeof(options));
		gzip.ReadBytes(&optionBlock, sizeof(optionBlock));
		gzip.ReadBytes(&panBinding, sizeof(panBinding));
		gzip.ReadBytes(&reservedAudio[0], sizeof(int));
		gzip.ReadBytes(&reservedAudio[1], sizeof(int));
		configTail.ReadNarrow(&gzip);
		hydrated = 1;
		chain.Deserialize(&gzip);
		signature = expectedSignature;
		committed = 1;
	} catch (CDSException* error) {
		error->objectVtable->release(error);
		InstallFactoryDefaults();
		hydrated = 1;
	}
	CDSAudioPlayer::SetPanPreview(panBinding);
}
// !FUNC 0x0040a440 END

// !FUNC 0x00437ed0 BEGIN
/* 437ED0-437F3D 0006D */
void BulanciRegistry::Key::ThrowRegKeyException(long error, const wchar_t* name) {
    CDsString fullPath;
    fullPath.Format(L"%s\\%s", path.Data(), name);
    CDSRegKeyException::ThrowFromWin32(error, fullPath);
}
// !FUNC 0x00437ed0 END

// !FUNC 0x00401450 BEGIN
/* 401450-4014AC 0005C */
CDSFileFind::~CDSFileFind() {
    Close();
}
// !FUNC 0x00401450 END

// !FUNC 0x004331e0 BEGIN
/* 4331E0-4331F3 00013 */
void CDSFileFind::Close() {
    if (handle != INVALID_HANDLE_VALUE)
        FindClose(handle);
}
// !FUNC 0x004331e0 END

// !FUNC 0x00437fb0 BEGIN
/* 437FB0-437FDF 0002F */
void BulanciRegistry::Key::WriteDword(const wchar_t* name, uint value) {
    const DWORD dword = 4;
    long error = RegSetValueExW(handle, name, 0, dword, reinterpret_cast<const BYTE*>(&value), sizeof(value));
    if (error)
        ThrowRegKeyException(error, name);
}
// !FUNC 0x00437fb0 END

// !FUNC 0x00437d60 BEGIN
/* 437D60-437E1A 000BA */
void BulanciRegistry::Key::Create(uint root, CDsString subkey, uint access) {
    const wchar_t* name = subkey.Data();
    if (!name)
        name = *reinterpret_cast<const wchar_t**>(&PTR_DAT_004b00c8);
    DWORD disposition;
    long result = RegCreateKeyExW(root, name, 0, 0, 0, access, 0, &handle, &disposition);
    if (result) {
        handle = 0;
        CDSRegKeyException::ThrowFromWin32(result, subkey);
    }
    path = subkey;
}
// !FUNC 0x00437d60 END

// !FUNC 0x00437b00 BEGIN
/* 437B00-437B14 00014 */
void BulanciRegistry::Key::Close() {
    RegCloseKey(handle);
    handle = 0;
}
// !FUNC 0x00437b00 END

// !FUNC 0x004095b0 BEGIN
/* 4095B0-409612 00062 */
// Defined inline in CBulanci.h.
// !FUNC 0x004095b0 END

// !FUNC 0x00409510 BEGIN
/* 409510-4095A7 00097 */
BulanciRegistry::Key::Key(uint root, CDsString subkey, uint access) : handle(0) {
    Create(root, subkey, access);
}
// !FUNC 0x00409510 END

// !FUNC 0x0040a380 BEGIN
/* 40A380-40A43B 000BB */
CBulanciConfigStore::~CBulanciConfigStore() {
    SaveConfigToRegistry();
    ClearProfiles();
    ClearLevels();
}
// !FUNC 0x0040a380 END

// !FUNC 0x00409f20 BEGIN
/* 409F20-409F5D 0003D */
void CBulanciConfigStore::ClearLevels() {
    int count = levels.size;
    while (count)
        delete static_cast<Level*>(levels.entries[--count]);
    levels.Clear();
}
// !FUNC 0x00409f20 END

// !FUNC 0x004090c0 BEGIN
/* 4090C0-4090FE 0003E */
void CBulanciConfigStore::ClearProfiles() {
    uchar count = static_cast<uchar>(ProfileCount());
    while (count)
        delete ProfileAt(--count);
    profiles.Clear();
}
// !FUNC 0x004090c0 END

// !FUNC 0x00408ff0 BEGIN
/* 408FF0-409005 00015 */
int __cdecl CBulanciConfigStore::CompareLevels(const void* first, const void* second) {
    const Level* left = *static_cast<Level* const*>(first);
    const Level* right = *static_cast<Level* const*>(second);
    return left->sortOrder - right->sortOrder;
}
// !FUNC 0x00408ff0 END

// !FUNC 0x004097f0 BEGIN
/* 4097F0-40986A 0007A */
CBulanciConfigStore::Level::~Level() {
}
// !FUNC 0x004097f0 END

// !FUNC 0x00401a70 BEGIN
/* 401A70-401AEF 0007F */
uint CBulanci::HandleException(CDSException* error) {
    uint code = error->GetErrorCode();
    if (code != 4 && code != 20) {
        if (CMsgDialog::ShowModal(error->CDSException_GetMessageW()) == 0x8004)
            code = 20;
    }
    error->objectVtable->release(error);
    if (code == 20)
        _Globals::CDSView_PostMessage_NullSafe(static_cast<IDSEventHandler*>(DAT_004b3b8c), 0x100, 0x8004, 0, 0);
    return code;
}
// !FUNC 0x00401a70 END
