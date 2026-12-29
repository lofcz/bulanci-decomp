#include "CBulanci.h"

// !PROLOGUE BEGIN
#include "_Globals.h"
#include "CDSEasyMemStream.h"
#include "CDSGZipStream.h"
#include "CDSSimpleException.h"
#include "CDSException.h"
#include "IDSStream.h"
#include "CDSFlxFile.h"
#include "CDSWav.h"
#include <string.h>
#include "CDSScript.h"
#include "CDSDsmFile.h"
#include "CLevelScript.h"
#include "CDSApiException.h"
#include "CMsgDialog.h"
#include "CScore.h"
#include "CSetupDlg.h"
#include "CPoem.h"
#include "CHistoryScript.h"
#include "CHelpScript.h"
#include "CDSAudioPlayer.h"
#include "CDSStrmResInfo.h"
#include "CDSHeapBuffer.h"
#include "CDSResourceSign.h"
#include "CDSFileStream.h"
#include "CDSStreamStorage.h"
#include "CAdvertising.h"
#include "CMenu.h"
#include "CGunMouse.h"
#include "CDate.h"
extern "C" void __cdecl srand(uint seed);
extern "C" void __cdecl qsort(void*, size_t, size_t, int (__cdecl *)(const void*, const void*));

extern "C" __declspec(dllimport) DWORD __stdcall GetModuleFileNameW(HMODULE, wchar_t*, DWORD);

const wchar_t* bulanciRegistryPath = L"Software\\SleepTeam\\Bulanci";
const wchar_t* emptyFilePath = L"";
uint startupResources[] = {
    0x10139, 0x1013c, 0x1013d, 0x1013e, 0x10013, 0x1001c, 0x1001d, 0x1001e, 0x1001f, 0x10020,
    0x10021, 0x10043, 0x10044, 0x1004b, 0x1004c, 0x10093, 0x10094, 0x1006c, 0x1006d, 0x1006e,
    0x1006f, 0x10070, 0x10075, 0x10076, 0x10077, 0x10078, 0x10079, 0x1007a, 0x1007b, 0x1007c,
    0x10080, 0x10081, 0x10082, 0x10083, 0x10084, 0x10085, 0x10086, 0x10087, 0x10088, 0x10089,
    0x1008a, 0x1008b, 0x1008c, 0x1008d, 0x1008e, 0x1008f, 0x10090, 0x10091, 0x10092, 0x10095,
    0x100a6, 0x100a9, 0x100ac, 0x100ad, 0x100ae, 0x100af, 0x100b3, 0x100c4, 0x100c6, 0x100c8,
    0x100ca, 0x100d4, 0x100d5, 0x10109, 0x1010a, 0x1010b, 0x1010d, 0x1010e, 0x1010f, 0x10110,
    0x10111, 0x10112, 0x10113, 0x10114, 0x10127, 0x10128, 0x10129, 0x1012a, 0x1012b, 0x1012c,
    0x1012d, 0x1012e, 0x100b4, 0x100b5, 0x100b6, 0x100b7, 0x100b8, 0x100b9, 0x100ba, 0x100bb,
    0x100bc, 0x100bd, 0x100be, 0x100bf, 0x100c0, 0x100c1, 0x100c2, 0x100c3, 0x10096, 0x100a4,
    0x10097, 0x10098, 0x10099, 0x1009a, 0x1009b, 0x1009c, 0x1009d, 0x1009e, 0x1009f, 0x1012f
};

const wchar_t* configValueName = L"Config";
uchar defaultProfiles[4][6] = {
    {0xcb, 0xcd, 0xc8, 0xd0, 0x39, 0x2e},
    {0x1f, 0x21, 0x12, 0x20, 0x1e, 0x10},
    {0x24, 0x26, 0x17, 0x25, 0x32, 0x31},
    {0x4b, 0x4d, 0x48, 0x4c, 0x52, 0x4f}
};
uchar defaultPrimary[6] = {0x0, 0x0, 0x2, 0x0, 0x2, 0x4};
uchar defaultSecondary[6] = {0x0, 0x1, 0x3, 0x1, 0x2, 0x3};
const wchar_t* defaultLabels[6] = {
    L"Bul\u00edk", L"Bul\u00edk", L"Uzl\u00edk", L"Bul\u00edk", L"Uzl\u00edk", L"Mazl\u00edk"
};
extern const wchar_t defaultLevel[] = L"0DDB62C1-2E2E-430c-A914-73AD2669796A";

extern "C" __declspec(dllimport) wchar_t* __stdcall GetCommandLineW();

const HANDLE INVALID_HANDLE_VALUE = reinterpret_cast<HANDLE>(-1);

extern "C" __declspec(dllimport) BOOL __stdcall DeleteFileW(const wchar_t* path);

inline const wchar_t* FilePathOrEmpty(const CDsString& path) {
    return path.Buffer() ? path.Buffer() : emptyFilePath;
}

static inline void RestorePan(int value) { CDSAudioPlayer::SetPanPreview(value); }
static inline int ViewLeft(CDSView* view) { return view->GetBounds().left; }
static inline int ViewTop(CDSView* view) { return view->GetBounds().top; }

static inline void CenterWindow(CDSView& dialog, CDSView* parent) {
    const CDSRect& area = parent->GetBounds();
    const CDSRect& box = dialog.GetBounds();
    dialog.SetPosition(((area.right - area.left) - (box.right - box.left)) / 2,
                       ((area.bottom - area.top) - (box.bottom - box.top)) / 2);
    dialog.OffsetRectAndAdapt(ViewLeft(parent), ViewTop(parent));
}
// !PROLOGUE END

// !FUNC 0x0047aff0 BEGIN
/* 47AFF0-47B015 00025 */
ClassRegEntry bulanciClass(2000, reinterpret_cast<ClassRegEntry*>(&DAT_004b3b20), CBulanci::CreateObject);
// !FUNC 0x0047aff0 END

// !FUNC 0x0047de40 BEGIN
/* 47DE40-47DE41 00001 */
// Compiler-generated exit callback for bulanciClass.
// !FUNC 0x0047de40 END

// !FUNC 0x00402680 BEGIN
/* 402680-4026E4 00064 */
extern "C" int __stdcall WinMain(HINSTANCE instance, HINSTANCE, char* commandLine, int) {
    return CDSApp::AppMain(instance, CDsShortWideConversion(commandLine).text, &bulanciClass);
}
// !FUNC 0x00402680 END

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
        base = emptyFilePath;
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

// !FUNC 0x00401af0 BEGIN
/* 401AF0-401BD3 000E3 */
void CBulanci::OpenNetworkSession() {
    try {
        menu->CMenu_SetButtonsBright(false);
        game.OpenNetworkSession();
        _Globals::CDSView_PostMessage_NullSafe(static_cast<IDSEventHandler*>(menu), 0x100, 0x80ce, 0, 0);
    } catch (CDSException* error) {
        if (HandleException(error) != 20)
            _Globals::CDSView_PostMessage_NullSafe(static_cast<IDSEventHandler*>(menu), 0x100, 0xc9, 0, 0);
    }
    menu->CMenu_SetButtonsBright(true);
}
// !FUNC 0x00401af0 END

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

// !FUNC 0x00401d70 BEGIN
/* 401D70-401D78 00008 */
// Generated from the inline CDSPtrSlotVec destructor.
// !FUNC 0x00401d70 END

// !FUNC 0x00401d80 BEGIN
/* 401D80-402176 003F6 */
IDSStorage* CBulanci::OpenPackStream(CDsString path, int embedded, int throwOnError) {
    CDsString extension = path.GetPathExtension().Lower();
    if (extension.Compare(L"eap") && extension.Compare(L"exe"))
        return 0;
    CDSStreamRef file(new CDSFileStream(path, 0x11));
    if (embedded) {
        const int words = 1000000;
        CDSHeapBuffer buffer(words * sizeof(uint));
        file->Seek(0, 0);
        file->ReadBytes(buffer.get(), words * sizeof(uint));
        const uint* data = reinterpret_cast<const uint*>(buffer.get());
        for (int i = 0; i < words; i += 1024) {
            if (data[i] == 0x50495a47) {
                file->Seek(i * 4, 0);
                break;
            }
        }
    }
    try {
        CDSStreamRef gzip;
        CDSStreamReference<IDSStorage> storage;
        try {
            gzip = new CDSGZipStream(file, false);
            storage = new CDSStreamStorage(gzip);
        } catch (CDSException* error) {
            if (throwOnError)
                throw error;
            error->ReleaseObject();
        }
        if (!storage)
            return 0;
        if (embedded)
            return storage.Detach();
        int remaining = storage->GetCount();
        while (remaining--) {
            CDSStrmResInfo* entry = storage->GetEntry(remaining);
            uint classId = entry->GetType();
            if (classId != 94)
                continue;
            uint key = entry->resourceKey;
            CDSResourceSign* sign = reinterpret_cast<CDSResourceSign*>(storage->GetResource(key, 0));
            CDate minimum;
            minimum.SetDate(2006, 1, 16);
            if (sign->GetDate().Packed() >= minimum.Packed()) {
                sign->ReleaseObject();
                return storage.Detach();
            }
            sign->ReleaseObject();
            break;
        }
    } catch (CDSException* error) {
        if (throwOnError)
            throw error;
        error->ReleaseObject();
    }
    return 0;
}
// !FUNC 0x00401d80 END

// !FUNC 0x00402180 BEGIN
/* 402180-402285 00105 */
void CBulanci::CDSApp_PreCreateHook() {
    CBulanciConfigStore& settings = game.Settings();
    wchar_t path[4096];
    if (!GetModuleFileNameW(0, path, 4096))
        CDSApiException::CDSApiException_ThrowFromGetLastError();
    IDSStorage* pack = OpenPackStream(path, true, true);
    resources.Reset(pack);
    AssignResourceIndexSlot(1, new CGunMouse);
    settings.BuildLevelResourceTable();
}
// !FUNC 0x00402180 END

// !FUNC 0x00402290 BEGIN
/* 402290-402490 00200 */
void CBulanci::ShowSetupDialog(CDSView* parent) {
    CBulanciConfigStore& settings = game.Settings();
    CSetupDlg dialog;
    dialog.SetVolumeBinding(settings.panBinding);
    CenterWindow(dialog, parent);
    ushort result = dialog.CDSView_DoModal(this);
    switch (result) {
    case 0x8002:
        settings.panBinding = dialog.GetVolumeBinding();
        break;
    case 0x8004:
    case 0x80cc:
    case 0x80cd:
        parent->PostEvent(0x100, result, 0, 0);
        break;
    default:
        RestorePan(settings.panBinding);
    }
}
// !FUNC 0x00402290 END

// !FUNC 0x00402490 BEGIN
/* 402490-40267F 001EF */
void CBulanci::CDSApp_RouteSyntheticCloseEvent(ushort message, uint first, uint second) {
    if (message == 0xcc) {
        cursor = 1;
        menu = new CMenu(first, showScore, second != 0);
        showScore = false;
        ushort result = menu->CDSView_DoModal(this);
        delete menu;
        menu = 0;
        cursor = 0;
        switch (result) {
        case 0x8004:
        case 0x80cb:
            EndModal(0x8004);
            break;
        case 0x80c8:
            _Globals::CDSView_PostMessage_NullSafe(static_cast<IDSEventHandler*>(this), 0x100, 0xcd, 0, 0);
            break;
        }
    } else if (message == 0xcd) {
        if (StartGameAndShowPostMatchScore())
            _Globals::CDSView_PostMessage_NullSafe(static_cast<IDSEventHandler*>(this), 0x100, 0xcc, 0, 0);
    } else if (message == 0xf7) {
        {
            CAdvertising splash;
            splash.LoadSplashImage(0x1013a, 4000);
            splash.CDSView_DoModal(this);
        }
        PostEvent(0x100, 0xcc, 0, 1);
    } else {
        CDSView::CDSApp_RouteSyntheticCloseEvent(message, first, second);
    }
}
// !FUNC 0x00402490 END

// !FUNC 0x004026f0 BEGIN
/* 4026F0-402828 00138 */
CBulanci::CBulanci()
    : CDSApp(L"Bulanci", bulanciRegistryPath) {
    options |= 0x10;
    menu = 0;
    cursor = 0;
    bounds = CDSRect(0, 0, 800, 600);
    showScore = false;
    ClassRegEntry::InitializeClassIdLookup(reinterpret_cast<ClassRegEntry*>(&DAT_004b7d80));
    ClassRegEntry::InitializeClassIdLookup(reinterpret_cast<ClassRegEntry*>(&DAT_004b7e08));
    ClassRegEntry::InitializeClassIdLookup(reinterpret_cast<ClassRegEntry*>(&DAT_004b7dc4));
    ClassRegEntry::InitializeClassIdLookup(reinterpret_cast<ClassRegEntry*>(&DAT_004b7e4c));
    ClassRegEntry::InitializeClassIdLookup(&audioBankClass);
    ClassRegEntry::InitializeClassIdLookup(&dsmClass);
    ClassRegEntry::InitializeClassIdLookup(&levelScriptClass);
    ClassRegEntry::InitializeClassIdLookup(&poemClass);
    ClassRegEntry::InitializeClassIdLookup(&historyScriptClass);
    ClassRegEntry::InitializeClassIdLookup(&helpScriptClass);
}
// !FUNC 0x004026f0 END

// !FUNC 0x00402830 BEGIN
/* 402830-402836 00006 */
char** CBulanci::GetObjectClassTable() {
    return reinterpret_cast<char**>(&bulanciClass);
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
void CBulanci::OnCreate() {
    srand(CDateTime::LocalTime().time.ToMilliseconds());
    CDSApp::OnCreate();
    BuildResourceBank(startupResources, sizeof(startupResources) / sizeof(startupResources[0]), 0);
    CDSRegisteredObject* resource = resources->GetResource(0x10004, 0);
    if (cachedResource.value)
        cachedResource.value->ReleaseObject();
    cachedResource.value = reinterpret_cast<CDSAudioBank*>(resource);
    ResizeClientAndDisplayMode(800, 600, 6, true, true);
    _Globals::CDSView_PostMessage_NullSafe(static_cast<IDSEventHandler*>(this), 0x100, 0xf7, 0, 0);
}
// !FUNC 0x00402b20 END

// !FUNC 0x00402bc0 BEGIN
/* 402BC0-402C2D 0006D */
void CBulanci::ReleaseResourceBank(CDSPtrSlotVec* bank) {
    for (uint remaining = bank->count; remaining; ) {
        CDSObject* resource = static_cast<CDSObject*>(bank->entries[--remaining]);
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
void CBulanci::ReleaseObject() {
    if (cachedResource.value)
        cachedResource.value->ReleaseObject();
    cachedResource.value = 0;
    CDsString pattern;
    pattern.Format(L"%s*.tmp", CDsString::TempDirectory().Buffer());
    CDSFileFind files(pattern);
    while (files.Found()) {
        DeleteFileW(FilePathOrEmpty(files.GetPath()));
        files.Next();
    }
    for (int count = resourceBanks.size; count; )
        ReleaseResourceBank(static_cast<CDSPtrSlotVec*>(resourceBanks.entries[--count]));
    CDSApp::ReleaseObject();
}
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
        gzip.WriteBytes(&reservedAudio, sizeof(int));
        gzip.WriteBytes(&historyPage, sizeof(int));
        CDsString(configTail).WriteNarrow(&gzip);
        chain.Serialize(&gzip);
        gzip.CloseInt();
        gzip.flags = IDSStream::Closed;

        BulanciRegistry::Key key(0x80000002, bulanciRegistryPath, 0xf003f);
        key.WriteBinary(configValueName, &memory);
    } catch (CDSException* error) {
        error->ReleaseObject();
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
            storage->AddRef();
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
    reservedAudio = 0;
    historyPage = 0;
    committed = 1;
}
// !FUNC 0x0040a290 END

// !FUNC 0x00422550 BEGIN
/* 422550-4225FC 000AC */
CDSAudioPlayer* CBulanci::CreateAudioPlayerFromResource(uint channel, uint key, uint position, IDSEventHandler* receiver, bool loop) {
    CDSRegisteredObject* resource = static_cast<CBulanci*>(DAT_004b3b88)->game.GetResource(key);
    CDSAudioSourceRef audio(resource);
    audio.source->GetSourceInfo();
    return CDSAudioPlayer::Create(channel, audio.source, position, receiver, loop);
}
// !FUNC 0x00422550 END

// !FUNC 0x0040a440 BEGIN
/* 40A440-40A671 00231 */
void CBulanciConfigStore::LoadConfigFromRegistry() {
	const uchar expectedSignature = 0xb4;
	try {
		BulanciRegistry::Key key(0x80000002, bulanciRegistryPath, 0xf003f);
		CDSEasyMemStream memory(0x1000, 0x800);
		key.ReadBinary(
		    configValueName, &memory);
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
		gzip.ReadBytes(&reservedAudio, sizeof(int));
		gzip.ReadBytes(&historyPage, sizeof(int));
		configTail.ReadNarrow(&gzip);
		hydrated = 1;
		chain.Deserialize(&gzip);
		signature = expectedSignature;
		committed = 1;
	} catch (CDSException* error) {
		error->ReleaseObject();
		InstallFactoryDefaults();
		hydrated = 1;
	}
	RestorePan(panBinding);
}
// !FUNC 0x0040a440 END

// !FUNC 0x00401450 BEGIN
/* 401450-4014AC 0005C */
CDSFileFind::~CDSFileFind() {
    Close();
}
// !FUNC 0x00401450 END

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
    error->ReleaseObject();
    if (code == 20)
        _Globals::CDSView_PostMessage_NullSafe(static_cast<IDSEventHandler*>(DAT_004b3b8c), 0x100, 0x8004, 0, 0);
    return code;
}
// !FUNC 0x00401a70 END

// !FUNC 0x00401280 BEGIN
/* 401280-40128B 0000B */
CGame* __stdcall CBulanci::GetCurrentGame() {
    return static_cast<CBulanci*>(DAT_004b3b88)->GetGame();
}
// !FUNC 0x00401280 END

// !FUNC 0x0040a680 BEGIN
/* 40A680-40A724 000A4 */
CBulanciConfigStore::CBulanciConfigStore() {
    hydrated = 0;
    LoadConfigFromRegistry();
}
// !FUNC 0x0040a680 END

// !FUNC 0x004097d0 BEGIN
/* 4097D0-4097DA 0000A */
// Generated for the array of control bindings.
// !FUNC 0x004097d0 END

// !FUNC 0x004097e0 BEGIN
/* 4097E0-4097F0 00010 */
// Generated for the array of control bindings.
// !FUNC 0x004097e0 END

// !FUNC 0x00401040 BEGIN
/* 401040-401045 00005 */
void CBulanci::CDSView_DispatchEvent(CDSEventRecord* event) {
    CDSApp::CDSView_DispatchEvent(event);
}
// !FUNC 0x00401040 END

// !FUNC 0x004167d0 BEGIN
/* 4167D0-4167D5 00005 */
void CBulanci::Render() {
    CDSApp::Render();
}
// !FUNC 0x004167d0 END

// !FUNC 0x00401050 BEGIN
/* 401050-401057 00007 */
uchar* CBulanci::GetLobbySettings() {
    return game.LobbySettings();
}
// !FUNC 0x00401050 END
