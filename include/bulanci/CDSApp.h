#pragma once

#include <globals.h>
#include "CDSView.h"
#include "CDSBackBuffer.h"
#include "CDSClassRegistry.h"
#include "IDSStorage.h"
#include "CDSDirectSound.h"
#include "CDSMouse.h"
#include "IDSStream.h"

#pragma pack(push, 1)
struct tWAVEFORMATEX {
    WORD wFormatTag;
    WORD nChannels;
    DWORD nSamplesPerSec;
    DWORD nAvgBytesPerSec;
    WORD nBlockAlign;
    WORD wBitsPerSample;
    WORD cbSize;
};
#pragma pack(pop)

struct IDirectDraw;

class CDSApp : public CDSView {
public:
    enum { ClassId = 0x18, KeyCount = 256 };
    enum KeyState {
        KeyDown = 1, SystemKeyDown = 2, SuppressKeyDown = 4,
        AnyKeyDown = KeyDown | SystemKeyDown
    };

private:
    enum { AppOptions = Focusable | Application | ValidateOnExit };
    enum { Stereo = 2, SampleRate = 22050, BitsPerSample = 16 };
    enum { SurfaceDefault = -1 };

    struct MousePosition {
        int coordinates[2];
        MousePosition() { Set(0, 0); }
        void Set(int x, int y) {
            coordinates[0] = x;
            coordinates[1] = y;
        }
    };

    struct DirtyRectList {
        enum { GrowthStep = 8, MaxExtraPixels = 5000, MaxExtraPercent = 40 };
        typedef int (__cdecl *Compare)(const CDSRect*, const CDSRect*);

        CDSRect* entries;
        int capacity;
        int count;
        int growth;

        DirtyRectList() : entries(NULL), capacity(0), count(0), growth(GrowthStep) {}
        ~DirtyRectList() { Clear(); Resize(0); }
        void Clear() { count = 0; }
        CDSRect& operator[](int index) { return entries[index]; }
        static void Construct(CDSRect* first, int length);
        int Find(const CDSRect& area, Compare compare, int length) const;
        static void Move(CDSRect* destination, const CDSRect* source, int length);
        void Resize(int length);
        void EnsureCapacity(int length);
        int InsertAt(const CDSRect& area, int index);
        int Insert(const CDSRect& area, Compare compare, bool allowDuplicates);
    };

    CDsString applicationName;
    CDsString registryPath;

    const wchar_t* WindowClassName() const {
        return applicationName.Data() ? applicationName.Data() : emptyAppText;
    }
    static uchar KeyMask(bool systemKey) { return KeyDown + systemKey; }

public:
    CDSStreamReference<IDSStorage> resources;

private:
    IDirectDraw* directDraw;
    DrawSurface* primarySurface;
    CDSBackBuffer backBuffer;
    CDSRect displayBounds;
    int displayFormat;
    int requestedFormat;
    bool windowed;

    CDSStreamReference<CDSMouse> currentMouse;
    CDSStreamReference<CDSMouse> pendingMouse;
    MousePosition mousePosition;
    MousePosition queuedMousePosition;
    uchar keyState[KeyCount];

    CDSDirectSound sound;
    DirtyRectList pendingRedraws;
    DirtyRectList surfaceChanges;
    bool appActive;
    bool canPresent;
    uint reserved;
    uint mouseIndex;

public:
    IDSImage* GetBackBuffer() { return &backBuffer; }
    int GetDisplayFormat() const { return displayFormat; }
    const int* GetMousePosition() const { return mousePosition.coordinates; }
    const uchar* GetKeyboardState() const { return keyState; }
    uchar GetKeyState(uchar key) const { return keyState[key]; }

    virtual void OnCreate();
    static int AppMain(HINSTANCE instance, const wchar_t* commandLine, ClassRegEntry* appClass);
    virtual ushort Run();
    void SyncKeyLatchAfterModal(const uchar* saved);
    void ClearKeyBlocks();
    virtual void CDSApp_PreCreateHook();
    virtual void SetCommandLine(const wchar_t*) {}
    virtual int WndProcDispatch(uint message, WPARAM wParam, LPARAM lParam);
    virtual void OnActivateApp(bool activate);
    void InitDirectDraw();
    void UpdateDisplayBounds();
    DrawSurface* CreateSurface(int width, int height, int caps);
    void ReleaseDirectDraw();
    void OnDestroy();
    static LRESULT __stdcall WindowProc(HWND window, UINT message, WPARAM wParam, LPARAM lParam);
    void QueueKeyEvent(ushort category, uchar key, bool systemKey);
    void SetWindowed(bool enabled);
    void QueueMouseEvent(ushort category, ushort buttons, LPARAM coordinates);
    void ResizeClientAndDisplayMode(int width, int height, int format, bool allowFallback, bool force);
    static void InitAlphaBlendLut();
    virtual uint GetCursor(const int* point);
    virtual void CDSView_DispatchEvent(CDSEventRecord* event);
    CDSApp();
    static void* __cdecl CreateObject();
    void ReleaseSurfaces();
    virtual bool CDSView_OnKeyDown(uchar key, bool systemKey);
    bool HandleBlitResult(HRESULT result);
    uchar TryLockBackBuffer();
    void SetMouseIndex(uint index);
    void QueueDirtyRect(const RECT* area);
    void FlushDirtyRects();
    void FlushDirtyRectsIfFlagged();
    void RenderFrame();
    virtual void Invalidate(const RECT* rect, bool erase);
    void FrameBody();
    void PollEventsAndRunFrame();
    static void AssignResourceIndexSlot(int index, CDSObject* resource);
    void PumpTick();
    virtual ClassRegEntry* GetObjectClassTable();
    virtual ~CDSApp();
    virtual void ReleaseObject();
    static void CDSApp_InitClock();
    static void CDSApp_UpdateClock();
    static void ReleaseResourceIndexSlots();
    static void CDSApp_FillPCMWaveFormat(tWAVEFORMATEX* format, ushort channels, uint rate, ushort bits);
    static void CDSApp_FreeAlphaBlendLut();

    uchar CDSApp_RestoreLostSurfaces();
    CDSApp(const wchar_t* name, const wchar_t* registryKey);
    void CDSApp_AddDirtyRectCoalesced(DirtyRectList* list, const RECT* area);
    void CDSApp_AddDirtyRect(const RECT* area);
};
