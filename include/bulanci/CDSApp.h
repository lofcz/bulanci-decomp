#pragma once

#include <globals.h>
#include "CDSView.h"
#include "CDSBackBuffer.h"
#include "CDSClassRegistry.h"
#include "IDSStorage.h"
#include "CDSDirectSound.h"
#include "CDSMouse.h"
#include "IDSStream.h"

class CDSApp : public CDSView {
public:
    enum { ClassId = 0x18, KeyCount = 256 };
    static ClassRegEntry classInfo;
    enum KeyState {
        KeyDown = 1, SystemKeyDown = 2, SuppressKeyDown = 4,
        AnyKeyDown = KeyDown | SystemKeyDown
    };

private:
    enum { AppOptions = Focusable | Application | ValidateOnExit };
    enum { Stereo = 2, SampleRate = 22050, BitsPerSample = 16 };
    enum { SurfaceDefault = -1 };

    struct DirtyRectList {
        enum { GrowthStep = 8, MaxExtraPixels = 5000, MaxExtraPercent = 40 };
        typedef int (__cdecl *Compare)(const CDSRect*, const CDSRect*);

        CDSRect* entries;
        int capacity;
        int count;
        int growth;

        DirtyRectList() : entries(NULL), capacity(0), count(0), growth(GrowthStep) {}
        ~DirtyRectList() {
            Clear();
            Resize(0);
        }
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

    static const wchar_t* windowedValueName;
    static const wchar_t* emptyAppText;
    static const wchar_t* appLineBreak;

    static HINSTANCE appInstance;
    static HWND mainWindow;
    static uint elapsedMilliseconds;
    static uint startMilliseconds;
    static CDSPtrSlotVec registeredResources;
    static uint registeredResourceCount;

    CDsString applicationName;
    CDsString registryPath;

    const wchar_t* WindowClassName() const {
        return applicationName.Data() ? applicationName.Data() : emptyAppText;
    }
    void InvalidateScreen() { Invalidate(&bounds, true); }
    static uchar KeyMask(bool systemKey) { return KeyDown + systemKey; }

public:
    CDSReference<IDSStorage> resources;

private:
    IDirectDraw* directDraw;
    IDirectDrawSurface* primarySurface;
    CDSBackBuffer backBuffer;
    CDSRect displayBounds;
    CDSRasterBlit::Format displayFormat;
    CDSRasterBlit::Format requestedFormat;
    bool windowed;

    CDSReference<CDSMouse> currentMouse;
    CDSReference<CDSMouse> pendingMouse;
    IDSImage::Point mousePosition;
    IDSImage::Point queuedMousePosition;
    uchar keyState[KeyCount];

    CDSDirectSound sound;
    DirtyRectList pendingRedraws;
    DirtyRectList surfaceChanges;
    bool appActive;
    bool canPresent;
    uint reserved;
    uint mouseIndex;

public:
    static HINSTANCE GetInstanceHandle() { return appInstance; }
    static HWND GetMainWindow() { return mainWindow; }
    static uint GetElapsedTime() { return elapsedMilliseconds; }

    IDSImage* GetBackBuffer() { return &backBuffer; }
    CDSRasterBlit::Format GetDisplayFormat() const { return displayFormat; }
    const IDSImage::Point* GetMousePosition() const { return &mousePosition; }
    const uchar* GetKeyboardState() const { return keyState; }
    uchar GetKeyState(uchar key) const { return keyState[key]; }

    virtual void OnCreate();
    static int AppMain(HINSTANCE instance, const wchar_t* commandLine, ClassRegEntry* appClass);
    virtual ushort Run();
    void SyncKeyLatchAfterModal(const uchar* saved);
    void ClearKeyBlocks();
    virtual void BeforeCreate();
    virtual void SetCommandLine(const wchar_t*) {}
    virtual BOOL WndProcDispatch(UINT message, WPARAM wParam, LPARAM lParam);
    virtual void OnActivateApp(bool activate);
    void InitDirectDraw();
    void UpdateDisplayBounds();
    IDirectDrawSurface* CreateSurface(int width, int height, int caps);
    void ReleaseDirectDraw();
    void OnDestroy();
    static LRESULT CALLBACK WindowProc(HWND window, UINT message, WPARAM wParam, LPARAM lParam);
    void QueueKeyEvent(CDSEventRecord::Category category, uchar key, bool systemKey);
    void SetWindowed(bool enabled);
    void QueueMouseEvent(CDSEventRecord::Category category, ushort buttons, LPARAM coordinates);
    void ResizeClientAndDisplayMode(int width, int height, CDSRasterBlit::Format format, bool allowFallback,
                                    bool force);
    static void InitAlphaBlendLut();
    virtual uint GetCursor(const IDSImage::Point* point);
    virtual void HandleEvent(CDSEventRecord* event);
    CDSApp();
    static void* __cdecl CreateObject();
    void ReleaseSurfaces();
    virtual bool OnKeyDown(uchar key, bool systemKey);
    bool HandleBlitResult(HRESULT result);
    bool TryLockBackBuffer();
    void SetMouseIndex(uint index);
    void QueueDirtyRect(const RECT* area);
    void FlushDirtyRects();
    void FlushDirtyRectsIfFlagged();
    void RenderFrame();
    virtual void Invalidate(const RECT* rect = NULL, bool erase = false);
    void FrameBody();
    void PollEventsAndRunFrame();
    static void AssignResourceIndexSlot(int index, CDSObject* resource);
    void PumpTick();
    virtual ClassRegEntry* GetObjectClassTable();
    virtual ~CDSApp();
    virtual void ReleaseObject();
    static void InitClock();
    static void UpdateClock();
    static void ReleaseResourceIndexSlots();
    static void FreeAlphaBlendLut();

    bool RestoreLostSurfaces();
    CDSApp(const wchar_t* name, const wchar_t* registryKey);
    void MergeDirtyRect(DirtyRectList* list, const RECT* area);
    void AddDirtyRect(const RECT* area);
};

extern CDSApp* dsApp;
