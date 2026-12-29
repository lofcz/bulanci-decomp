#ifndef _C_D_S_APP
#define _C_D_S_APP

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
    struct MousePosition {
        int coordinates[2];
        MousePosition() { Set(0, 0); }
        void Set(int x, int y) {
            coordinates[0] = x;
            coordinates[1] = y;
        }
        operator const int*() const { return coordinates; }
        operator int*() { return coordinates; }
    };
    struct DirtyRectList {
        CDSRect* entries;
        int capacity;
        int count;
        int growth;

        DirtyRectList() : entries(0), capacity(0), count(0), growth(8) {}
        typedef int (__cdecl *Compare)(const CDSRect*, const CDSRect*);
        // !DECL 0x0042a040 BEGIN
        /* 42A040 */ static void Construct(CDSRect* first, int length);
        // !DECL 0x0042a040 END
        // !DECL 0x0042a070 BEGIN
        /* 42A070 */ int Find(const CDSRect& area, Compare compare, int length) const;
        // !DECL 0x0042a070 END
        // !DECL 0x0042a130 BEGIN
        /* 42A130 */ static void Move(CDSRect* destination, const CDSRect* source, int length);
        // !DECL 0x0042a130 END
        // !DECL 0x0042a910 BEGIN
        /* 42A910 */ void Resize(int length);
        // !DECL 0x0042a910 END
        // !DECL 0x0042a980 BEGIN
        /* 42A980 */ void EnsureCapacity(int length);
        // !DECL 0x0042a980 END
        // !DECL 0x0042ac20 BEGIN
        /* 42AC20 */ int InsertAt(const CDSRect& area, int index);
        // !DECL 0x0042ac20 END
        // !DECL 0x0042ae40 BEGIN
        /* 42AE40 */ ~DirtyRectList() { count = 0; Resize(0); }
        // !DECL 0x0042ae40 END
        // !DECL 0x0042ae50 BEGIN
        /* 42AE50 */ int Insert(const CDSRect& area, Compare compare, bool allowDuplicates);
        // !DECL 0x0042ae50 END
    };
    CDsString applicationName;
    CDsString registryPath;
    const wchar_t* WindowClassName() const {
        return applicationName.Data() ? applicationName.Data() : emptyAppText;
    }
public:
    enum { ClassId = 0x18 };
    typedef IDSStorage ResourceProvider;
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
public:
    CDSImage::Raster* GetBackBuffer() { return &backBuffer; }
    int GetDisplayFormat() const { return displayFormat; }
    MousePosition mousePosition;
private:
    MousePosition queuedMousePosition;
public:
    enum KeyState {
        KeyDown = 1, SystemKeyDown = 2, SuppressKeyDown = 4,
        AnyKeyDown = KeyDown | SystemKeyDown
    };
    enum { KeyCount = 256 };
    static uchar KeyMask(bool systemKey) { return KeyDown + systemKey; }
    uchar keyState[KeyCount];
private:
    CDSDirectSound sound;
    DirtyRectList pendingRects;
    DirtyRectList dirtyRects;
    bool active;
    bool flushDirtyRects;
    uint unknown278;
    uint mouseIndex;

public:
	// !DECL 0x0042a210 BEGIN
	/* 42A210 */ virtual void OnCreate();
	// !DECL 0x0042a210 END
	// !DECL 0x0042aa60 BEGIN
	/* 42AA60 */ static int AppMain(HINSTANCE instance, const wchar_t* commandLine, ClassRegEntry* appClass);
	// !DECL 0x0042aa60 END
	// !DECL 0x00429d60 BEGIN
	/* 429D60 */ virtual ushort Run();
	// !DECL 0x00429d60 END
	// !DECL 0x00429f70 BEGIN
	/* 429F70 */ void SyncKeyLatchAfterModal(const uchar* saved);
	// !DECL 0x00429f70 END
	// !DECL 0x00429d90 BEGIN
	/* 429D90 */ void ClearKeyBlocks();
	// !DECL 0x00429d90 END
	// !DECL 0x00467430 BEGIN
	/* 467430 */ virtual void CDSApp_PreCreateHook();
	// !DECL 0x00467430 END
	virtual void SetCommandLine(const wchar_t*) {}
	// !DECL 0x0042a660 BEGIN
	/* 42A660 */ virtual int WndProcDispatch(uint message, WPARAM wParam, LPARAM lParam);
	// !DECL 0x0042a660 END
	// !DECL 0x00429d00 BEGIN
	/* 429D00 */ virtual void OnActivateApp(bool activate);
	// !DECL 0x00429d00 END
	// !DECL 0x00429990 BEGIN
	/* 429990 */ void InitDirectDraw();
	// !DECL 0x00429990 END
	// !DECL 0x00429a80 BEGIN
	/* 429A80 */ void UpdateDisplayBounds();
	// !DECL 0x00429a80 END
	// !DECL 0x00429af0 BEGIN
	/* 429AF0 */ DrawSurface* CreateSurface(int width, int height, int caps);
	// !DECL 0x00429af0 END
	// !DECL 0x00429b90 BEGIN
	/* 429B90 */ void ReleaseDirectDraw();
	// !DECL 0x00429b90 END
	// !DECL 0x00429bb0 BEGIN
	/* 429BB0 */ void OnDestroy();
	// !DECL 0x00429bb0 END
	// !DECL 0x00429c00 BEGIN
	/* 429C00 */ static LRESULT __stdcall WindowProc(HWND window, UINT message, WPARAM wParam, LPARAM lParam);
	// !DECL 0x00429c00 END
	// !DECL 0x00429cc0 BEGIN
	/* 429CC0 */ void QueueKeyEvent(ushort category, uchar key, bool systemKey);
	// !DECL 0x00429cc0 END
	// !DECL 0x0042a500 BEGIN
	/* 42A500 */ void SetWindowed(bool enabled);
	// !DECL 0x0042a500 END
	// !DECL 0x0042a5c0 BEGIN
	/* 42A5C0 */ void QueueMouseEvent(ushort category, ushort buttons, LPARAM coordinates);
	// !DECL 0x0042a5c0 END
	// !DECL 0x0042a330 BEGIN
	/* 42A330 */ void ResizeClientAndDisplayMode(int width, int height, int format, bool allowFallback, bool force);
	// !DECL 0x0042a330 END
	// !DECL 0x00446550 BEGIN
	/* 446550 */ static void InitAlphaBlendLut();
	// !DECL 0x00446550 END
	// !DECL 0x004033a0 BEGIN
	/* 4033A0 */ virtual uint GetCursor(const int* point);
	// !DECL 0x004033a0 END
	// !DECL 0x00429db0 BEGIN
	/* 429DB0 */ virtual void CDSView_DispatchEvent(CDSEventRecord* event);
	// !DECL 0x00429db0 END
	// !DECL 0x0042afd0 BEGIN
	/* 42AFD0 */ CDSApp();
	// !DECL 0x0042afd0 END
	// !DECL 0x0042b910 BEGIN
	/* 42B910 */ static void* __cdecl CreateObject();
	// !DECL 0x0042b910 END
	// !DECL 0x00429a40 BEGIN
	/* 429A40 */ void ReleaseSurfaces();
	// !DECL 0x00429a40 END
	// !DECL 0x0042a000 BEGIN
	/* 42A000 */ virtual bool CDSView_OnKeyDown(uchar key, bool systemKey);
	// !DECL 0x0042a000 END
	// !DECL 0x0042a550 BEGIN
	/* 42A550 */ bool HandleBlitResult(HRESULT result);
	// !DECL 0x0042a550 END
	// !DECL 0x0042a590 BEGIN
	/* 42A590 */ uchar TryLockBackBuffer();
	// !DECL 0x0042a590 END
	// !DECL 0x0042add0 BEGIN
	/* 42ADD0 */ void SetMouseIndex(uint index);
	// !DECL 0x0042add0 END
	// !DECL 0x0042b8c0 BEGIN
	/* 42B8C0 */ void QueueDirtyRect(const RECT* area);
	// !DECL 0x0042b8c0 END
	// !DECL 0x0042bae0 BEGIN
	/* 42BAE0 */ void FlushDirtyRects();
	// !DECL 0x0042bae0 END
	// !DECL 0x0042bbe0 BEGIN
	/* 42BBE0 */ void FlushDirtyRectsIfFlagged();
	// !DECL 0x0042bbe0 END
	// !DECL 0x0042bc00 BEGIN
	/* 42BC00 */ void RenderFrame();
	// !DECL 0x0042bc00 END
	// !DECL 0x0042bd70 BEGIN
	/* 42BD70 */ virtual void Invalidate(const RECT* rect, bool erase);
	// !DECL 0x0042bd70 END
	// !DECL 0x0042bda0 BEGIN
	/* 42BDA0 */ void FrameBody();
	// !DECL 0x0042bda0 END
	// !DECL 0x0042be90 BEGIN
	/* 42BE90 */ void PollEventsAndRunFrame();
	// !DECL 0x0042be90 END
	// !DECL 0x0042f4b0 BEGIN
	/* 42F4B0 */ static void AssignResourceIndexSlot(int index, CDSObject* resource);
	// !DECL 0x0042f4b0 END
	// !DECL 0x0042be60 BEGIN
	/* 42BE60 */ void PumpTick();
	// !DECL 0x0042be60 END
	// !DECL 0x0042b130 BEGIN
	/* 42B130 */ virtual ClassRegEntry* GetObjectClassTable();
	// !DECL 0x0042b130 END
	// !DECL 0x0042b140 BEGIN
	// Generated by VC8 from the virtual destructor.
	// !DECL 0x0042b140 END
	// !DECL 0x0042b150 BEGIN
	// Generated by VC8 from the virtual destructor.
	// !DECL 0x0042b150 END
	// !DECL 0x0042b160 BEGIN
	// Generated by VC8 from the virtual destructor.
	// !DECL 0x0042b160 END
	// !DECL 0x0042b3d0 BEGIN
	/* 42B3D0 */ virtual ~CDSApp();
	// !DECL 0x0042b3d0 END
	// !DECL 0x0042b560 BEGIN
	/* 42B560 */ virtual void ReleaseObject();
	// !DECL 0x0042b560 END
	// !DECL 0x0042b8e0 BEGIN
	// Generated by VC8 from ReleaseObject.
	// !DECL 0x0042b8e0 END
	// !DECL 0x0042b8f0 BEGIN
	// Generated by VC8 from ReleaseObject.
	// !DECL 0x0042b8f0 END
	// !DECL 0x0042b900 BEGIN
	// Generated by VC8 from ReleaseObject.
	// !DECL 0x0042b900 END
	// !DECL 0x0042b980 BEGIN
	// Generated by VC8 from the virtual destructor.
	// !DECL 0x0042b980 END
	// !DECL 0x0042e770 BEGIN
	/* 42E770 */ static void CDSApp_InitClock();
	// !DECL 0x0042e770 END
	// !DECL 0x0042e790 BEGIN
	/* 42E790 */ static void CDSApp_UpdateClock();
	// !DECL 0x0042e790 END
	// !DECL 0x0042f530 BEGIN
	/* 42F530 */ static void ReleaseResourceIndexSlots();
	// !DECL 0x0042f530 END
	// !DECL 0x0043c9f0 BEGIN
	/* 43C9F0 */ static void CDSApp_FillPCMWaveFormat(tWAVEFORMATEX* format, ushort channels, uint rate, ushort bits);
	// !DECL 0x0043c9f0 END
	// !DECL 0x004465b0 BEGIN
	/* 4465B0 */ static void CDSApp_FreeAlphaBlendLut();
	// !DECL 0x004465b0 END

	// !DECL 0x00429bd0 BEGIN
	/* 429BD0 */ uchar CDSApp_RestoreLostSurfaces();
	// !DECL 0x00429bd0 END
	// !DECL 0x0042b170 BEGIN
	/* 42B170 */ CDSApp(const wchar_t* name, const wchar_t* registryKey);
	// !DECL 0x0042b170 END
	// !DECL 0x0042b5a0 BEGIN
	/* 42B5A0 */ void CDSApp_AddDirtyRectCoalesced(DirtyRectList* list, const RECT* area);
	// !DECL 0x0042b5a0 END
	// !DECL 0x0042b8a0 BEGIN
	/* 42B8A0 */ void CDSApp_AddDirtyRect(const RECT* area);
	// !DECL 0x0042b8a0 END
};

#endif
