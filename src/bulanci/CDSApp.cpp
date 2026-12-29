#include "CDSApp.h"
#include "CDSAllocator.h"

// !PROLOGUE BEGIN
#include "CDSPtrSlotVec.h"
#include "CDSQueue.h"
#include "CBulanci.h"
#include "CDSSimpleException.h"
#include "CDSApiException.h"
#include "CDSDirectXException.h"
#include "CDSClassRegistry.h"
#include "CDSFileStream.h"
#include <string.h>
#include <new>

struct WNDCLASSEXW {
    UINT cbSize;
    UINT style;
    LRESULT (__stdcall *lpfnWndProc)(HWND, UINT, WPARAM, LPARAM);
    int cbClsExtra;
    int cbWndExtra;
    HINSTANCE hInstance;
    HANDLE hIcon, hCursor, hbrBackground;
    const wchar_t* lpszMenuName;
    const wchar_t* lpszClassName;
    HANDLE hIconSm;
};
STATIC_ASSERT(sizeof(WNDCLASSEXW) == 0x30);

struct DrawClipper {
    struct Vtable {
        const void* methods00[2];
        ulong (__stdcall *Release)(DrawClipper*);
        const void* methods0C[5];
        HRESULT (__stdcall *SetHWnd)(DrawClipper*, DWORD, HWND);
    };
    const Vtable* vtable;
};

struct IDirectDraw {
    struct Vtable {
        const void* methods00[2];
        ulong (__stdcall *Release)(IDirectDraw*);
        const void* method0C;
        HRESULT (__stdcall *CreateClipper)(IDirectDraw*, DWORD, DrawClipper**, void*);
        const void* method14;
        HRESULT (__stdcall *CreateSurface)(IDirectDraw*, DrawSurfaceDesc*, DrawSurface**, void*);
        const void* methods1C[13];
        HRESULT (__stdcall *SetCooperativeLevel)(IDirectDraw*, HWND, DWORD);
        HRESULT (__stdcall *SetDisplayMode)(IDirectDraw*, DWORD, DWORD, DWORD);
    };
    const Vtable* vtable;
};

struct WindowMessage {
    HWND window;
    UINT message;
    WPARAM wParam;
    LPARAM lParam;
    DWORD time;
    long x, y;
};
STATIC_ASSERT(sizeof(WindowMessage) == 0x1c);
extern "C" {
    __declspec(dllimport) HRESULT __stdcall CoInitialize(void*);
    __declspec(dllimport) void __stdcall CoUninitialize();
    __declspec(dllimport) int __stdcall MessageBoxW(HWND, const wchar_t*, const wchar_t*, UINT);
    __declspec(dllimport) HANDLE __stdcall GetStockObject(int index);
    __declspec(dllimport) WORD __stdcall RegisterClassExW(const WNDCLASSEXW* windowClass);
    __declspec(dllimport) HWND __stdcall CreateWindowExW(DWORD, const wchar_t*, const wchar_t*,
        DWORD, int, int, int, int, HWND, HANDLE, HINSTANCE, void*);
    __declspec(dllimport) HWND __stdcall SetFocus(HWND window);
    __declspec(dllimport) int __stdcall GetSystemMetrics(int metric);
    __declspec(dllimport) BOOL __stdcall SetWindowPos(HWND, HWND, int, int, int, int, UINT);
    __declspec(dllimport) BOOL __stdcall GetClientRect(HWND, RECT*);
    __declspec(dllimport) BOOL __stdcall ClientToScreen(HWND, void*);
    __declspec(dllimport) HANDLE __stdcall SetCursor(HANDLE cursor);
    __declspec(dllimport) void __stdcall PostQuitMessage(int exitCode);
    __declspec(dllimport) LRESULT __stdcall DefWindowProcW(HWND, UINT, WPARAM, LPARAM);
    HRESULT __stdcall DirectDrawCreate(void*, IDirectDraw**, void*);
    __declspec(dllimport) BOOL __stdcall DestroyWindow(HWND window);
    __declspec(dllimport) BOOL __stdcall PeekMessageW(WindowMessage*, HWND, UINT, UINT, UINT);
    __declspec(dllimport) BOOL __stdcall TranslateMessage(const WindowMessage*);
    __declspec(dllimport) LRESULT __stdcall DispatchMessageW(const WindowMessage*);
}
#include "_Globals.h"
extern "C" __declspec(dllimport) DWORD __stdcall timeGetTime();
STATIC_ASSERT(sizeof(CDSView) == 0x68);
STATIC_ASSERT(sizeof(CDSBackBuffer) == 0x50);
STATIC_ASSERT(sizeof(CDSApp) == 0x280);
STATIC_ASSERT(sizeof(tWAVEFORMATEX) == 18);
// !PROLOGUE END

const wchar_t* windowedValueName = L"Windowed";
const wchar_t* emptyAppText = L"";
const wchar_t* appLineBreak = L"\r\n";

HINSTANCE appInstance;
HWND mainWindow;
CDSApp* dsApp;
CDSView* modalView;
CDSView* mouseOverView;
CDSRect renderClip;
unsigned int elapsedMilliseconds;
unsigned int startMilliseconds;
unsigned int registeredResourceCount;
void* alphaBlendTable;

// !FUNC 0x0047c570 BEGIN
ClassRegEntry dsAppClass(CDSApp::ClassId, &viewClass, CDSApp::CreateObject);
// !FUNC 0x0047c570 END

// !FUNC 0x0047e590 BEGIN
// VC8 generates the exit callback for dsAppClass.
// !FUNC 0x0047e590 END

// !FUNC 0x0042aa60 BEGIN
/* 42AA60-42AC14 001B4 */
int CDSApp::AppMain(HINSTANCE instance, const wchar_t* commandLine, ClassRegEntry* appClass) {
    CoInitialize(0);
    CDsString appName;
    try {
        appClass->factory();
        appName = dsApp->applicationName;
        appInstance = instance;
        dsApp->SetCommandLine(commandLine);
        dsApp->OnCreate();
        dsApp->Run();
        dsApp->ReleaseObject();
    } catch (CDSException* error) {
        const wchar_t* message = error->CDSException_GetMessageW();
        try {
            CDsString path;
            path.Format(L"%s.txt", appName.Data());
            CDSFileStream stream(path, 10);
            stream.WriteLine(message, appLineBreak);
        } catch (CDSException* nested) {
            nested->ReleaseObject();
        }
        if (dsApp) {
            MessageBoxW(mainWindow, message, appName.Data() ? appName.Data() : emptyAppText, 0x2010);
            dsApp->ReleaseObject();
        }
        error->ReleaseObject();
    }
    CoUninitialize();
    return 0;
}
// !FUNC 0x0042aa60 END

// !FUNC 0x004033a0 BEGIN
/* 4033A0-4033A5 00005 */
uint CDSApp::GetCursor(const int*) {
    return 0;
}
// !FUNC 0x004033a0 END

// !FUNC 0x00429db0 BEGIN
/* 429DB0-429F6D 001BD */
void CDSApp::CDSView_DispatchEvent(CDSEventRecord* event) {
    if (event->category & CDSEventRecord::MouseEvents) {
        memcpy(mousePosition.coordinates, event->mouse, sizeof(event->mouse));
        if (event->category & CDSEventRecord::MouseMove) {
            if (modalView)
                modalView->UpdateInputChainOnMouseMove();
            if (!mouseOverView)
                return;
            if (mouseOverView->GetEventMask() & CDSEventRecord::MouseMove)
                mouseOverView->OnMouseMove(event->mouse);
        }
        if (!mouseOverView)
            return;
        if (event->category & CDSEventRecord::MouseDown) {
            for (CDSView* target = mouseOverView; target; target = target->GetParent()) {
                if (target->GetEventMask() & CDSEventRecord::MouseDown) {
                    target->OnMouseDown(event->mouse, event->buttons);
                    break;
                }
            }
        }
        if (event->category & CDSEventRecord::MouseUp) {
            for (CDSView* target = mouseOverView; target; target = target->GetParent()) {
                if (target->GetEventMask() & CDSEventRecord::MouseUp) {
                    target->OnMouseUp(event->mouse, event->buttons);
                    break;
                }
            }
        }
        if (event->category & CDSEventRecord::DoubleClick) {
            for (CDSView* target = mouseOverView; target; target = target->GetParent()) {
                if (target->GetEventMask() & CDSEventRecord::DoubleClick) {
                    target->OnDoubleClick(event->mouse, event->buttons);
                    break;
                }
            }
        }
    } else if ((event->category & CDSEventRecord::KeyboardEvents) && modalView &&
               (modalView->GetEventMask() & event->category)) {
        switch (event->category) {
        case CDSEventRecord::KeyDown:
            if (!(keyState[event->keyboard.key] & SuppressKeyDown)) {
                keyState[event->keyboard.key] |= KeyMask(event->keyboard.systemKey);
                modalView->CDSView_OnKeyDown(event->keyboard.key, event->keyboard.systemKey);
            }
            break;
        case CDSEventRecord::KeyUp: {
            uchar mask = KeyMask(event->keyboard.systemKey);
            if (keyState[event->keyboard.key] & mask) {
                keyState[event->keyboard.key] &= ~mask;
                modalView->CDSView_OnKeyUp(event->keyboard.key, event->keyboard.systemKey);
            }
            break;
        }
        case CDSEventRecord::Character:
            modalView->CDSView_OnChar(event->keyboard.key);
            break;
        }
    } else {
        CDSView::CDSView_DispatchEvent(event);
    }
}
// !FUNC 0x00429db0 END


// !FUNC 0x0042afd0 BEGIN
/* 42AFD0-42B123 00153 */
CDSApp::CDSApp() : displayBounds(0, 0, 0, 0) {}
// !FUNC 0x0042afd0 END

// !FUNC 0x0042b910 BEGIN
/* 42B910-42B977 00067 */
void* __cdecl CDSApp::CreateObject() {
    return new CDSApp;
}
// !FUNC 0x0042b910 END

// !FUNC 0x0042b130 BEGIN
/* 42B130-42B136 00006 */
ClassRegEntry* CDSApp::GetObjectClassTable() {
    return &dsAppClass;
}
// !FUNC 0x0042b130 END

// !FUNC 0x0042b140 BEGIN
/* 42B140-42B148 00008 */
// Generated by VC8 from the virtual destructor.
// !FUNC 0x0042b140 END

// !FUNC 0x0042b150 BEGIN
/* 42B150-42B158 00008 */
// Generated by VC8 from the virtual destructor.
// !FUNC 0x0042b150 END

// !FUNC 0x0042b160 BEGIN
/* 42B160-42B168 00008 */
// Generated by VC8 from the virtual destructor.
// !FUNC 0x0042b160 END

// !FUNC 0x0042b3d0 BEGIN
/* 42B3D0-42B55F 0018F */
CDSApp::~CDSApp() {
    try {
        BulanciRegistry::Key key(0x80000002, registryPath, 0xf003f);
        key.WriteDword(windowedValueName, windowed);
    } catch (CDSException* error) {
        error->ReleaseObject();
    }
    CDSApp_FreeAlphaBlendLut();
    mouseOverView = 0;
    dsApp = 0;
}
// !FUNC 0x0042b3d0 END

// !FUNC 0x0042b560 BEGIN
/* 42B560-42B592 00032 */
void CDSApp::ReleaseObject() {
    if (mainWindow)
        DestroyWindow(mainWindow);
    SetMouseIndex(0);
    ReleaseResourceIndexSlots();
    delete this;
}
// !FUNC 0x0042b560 END

// !FUNC 0x0042b8e0 BEGIN
/* 42B8E0-42B8E8 00008 */
// Generated by VC8 from ReleaseObject.
// !FUNC 0x0042b8e0 END

// !FUNC 0x0042b8f0 BEGIN
/* 42B8F0-42B8F8 00008 */
// Generated by VC8 from ReleaseObject.
// !FUNC 0x0042b8f0 END

// !FUNC 0x0042b900 BEGIN
/* 42B900-42B908 00008 */
// Generated by VC8 from ReleaseObject.
// !FUNC 0x0042b900 END

// !FUNC 0x0042b980 BEGIN
/* 42B980-42B99E 0001E */
// Generated by VC8 from the virtual destructor.
// !FUNC 0x0042b980 END



// !FUNC 0x0042e770 BEGIN
/* 42E770-42E786 00016 */
void CDSApp::CDSApp_InitClock() {
    startMilliseconds = timeGetTime();
    elapsedMilliseconds = 0;
}
// !FUNC 0x0042e770 END

// !FUNC 0x0042e790 BEGIN
/* 42E790-42E7A2 00012 */
void CDSApp::CDSApp_UpdateClock() {
    elapsedMilliseconds = timeGetTime() - startMilliseconds;
}
// !FUNC 0x0042e790 END

// !FUNC 0x0042f530 BEGIN
/* 42F530-42F590 00060 */
void CDSApp::ReleaseResourceIndexSlots() {
    if (registeredResourceCount) {
        for (uint i = registeredResources.count; i != 0; ) {
            --i;
            if (registeredResources.entries[i]) {
                CDSObject* resource = static_cast<CDSObject*>(registeredResources.entries[i]);
                resource->ReleaseObject();
                registeredResources.entries[i] = 0;
            }
        }
        registeredResources.CDSPtrSlotVec_Resize(0);
        registeredResourceCount = 0;
    }
}
// !FUNC 0x0042f530 END

// !FUNC 0x0043c9f0 BEGIN
/* 43C9F0-43CA3A 0004A */
void CDSApp::CDSApp_FillPCMWaveFormat(tWAVEFORMATEX* format, ushort channels, uint rate, ushort bits) {
    format->wFormatTag = WAVE_FORMAT_PCM;
    format->nChannels = channels;
    format->nSamplesPerSec = rate;
    format->wBitsPerSample = bits;
    format->nBlockAlign = static_cast<WORD>(channels * bits / 8);
    format->nAvgBytesPerSec = rate * format->nBlockAlign;
    format->cbSize = 0;
}
// !FUNC 0x0043c9f0 END

// !FUNC 0x004465b0 BEGIN
/* 4465B0-4465CF 0001F */
void CDSApp::CDSApp_FreeAlphaBlendLut() {
    if (alphaBlendTable) {
        dsAllocator.Free(alphaBlendTable);
        alphaBlendTable = 0;
    }
}
// !FUNC 0x004465b0 END

// !FUNC 0x00467430 BEGIN
/* 467430-467431 00001 */
// Shared by several empty virtual hooks, including stream flush.
void CDSApp::CDSApp_PreCreateHook() {}
// !FUNC 0x00467430 END

// !FUNC 0x00429bd0 BEGIN
/* 429BD0-429BF6 00026 */
uchar CDSApp::CDSApp_RestoreLostSurfaces() {
    return SUCCEEDED(primarySurface->Restore()) && backBuffer.RestoreSurface();
}
// !FUNC 0x00429bd0 END

// !FUNC 0x0042b170 BEGIN
/* 42B170-42B3C4 00254 */
CDSApp::CDSApp(const wchar_t* name, const wchar_t* registryKey)
    : applicationName(name), registryPath(registryKey), displayBounds(0, 0, 0, 0) {
    appInstance = 0;
    mainWindow = 0;
    directDraw = 0;
    primarySurface = 0;
    dsApp = this;
    mouseOverView = this;
    active = true;
    flushDirtyRects = true;
    windowed = false;
    unknown278 = 0;
    mouseIndex = 0;
    memset(keyState, 0, sizeof(keyState));
    viewFlags |= MouseOver;
    options |= 0x43;
    displayFormat = 7;
    requestedFormat = 7;
    EnableEvents(0x77f);
    InitAlphaBlendLut();
    try {
        BulanciRegistry::Key key;
        key.Open(0x80000002, registryPath, 0x20019);
        windowed = key.ReadDword(windowedValueName) != 0;
    } catch (CDSException* error) {
        error->ReleaseObject();
    }
}
// !FUNC 0x0042b170 END

// !FUNC 0x0042b5a0 BEGIN
/* 42B5A0-42B895 002F5 */
void CDSApp::CDSApp_AddDirtyRectCoalesced(DirtyRectList* list, const RECT* area) {
    CDSRect clipped(area->left, area->top, area->right, area->bottom);
    clipped.Intersect(bounds);
    if (clipped.IsEmpty())
        return;

    int closest = -1;
    int empty = -1;
    uint leastWaste = ~0u;
    uint pixels = clipped.Area();
    for (int i = list->count; i; ) {
        CDSRect& item = list->entries[--i];
        if (!item.IsEmpty()) {
            if (item == clipped)
                return;
            if (item.Contains(clipped))
                return;
            if (clipped.Contains(item)) {
                item.right = item.left;
                continue;
            }

            // Both temporary rectangles copy the two corners by assignment.
            CDSRect overlap(0, 0, 0, 0);
            overlap = item;
            overlap.Intersect(clipped);
            if (!overlap.IsEmpty()) {
                CDSRect combined(0, 0, 0, 0);
                combined = item;
                combined.Union(clipped);
                uint waste = combined.Area() + overlap.Area() - item.Area() - pixels;
                if (waste < leastWaste) {
                    leastWaste = waste;
                    closest = i;
                }
            }
        } else {
            empty = i;
        }
    }

    if (closest >= 0) {
        CDSRect& item = list->entries[closest];
        bool merge = leastWaste <= 5000;
        if (!merge) {
            CDSRect combined(static_cast<const RECT&>(item));
            combined.Union(clipped);
            merge = leastWaste * 100 / combined.Area() < 40;
        }
        if (merge) {
            clipped.Union(item);
            item.right = item.left;
            CDSApp_AddDirtyRectCoalesced(list, &clipped);
            return;
        }
    }
    if (empty >= 0)
        list->entries[empty] = clipped;
    else
        list->Insert(clipped, 0, true);
}
// !FUNC 0x0042b5a0 END

// !FUNC 0x0042b8a0 BEGIN
/* 42B8A0-42B8B4 00014 */
void CDSApp::CDSApp_AddDirtyRect(const RECT* area) {
    CDSApp_AddDirtyRectCoalesced(&dirtyRects, area);
}
// !FUNC 0x0042b8a0 END

// !FUNC 0x00429a40 BEGIN
/* 429A40-429A74 00034 */
void CDSApp::ReleaseSurfaces() {
    backBuffer.ReleaseSurface();
    if (primarySurface)
        primarySurface->Release();
    primarySurface = 0;
    displayFormat = 7;
    requestedFormat = 7;
}
// !FUNC 0x00429a40 END

// !FUNC 0x00429d00 BEGIN
/* 429D00-429D56 00056 */
void CDSApp::OnActivateApp(bool activate) {
    if (activate == active)
        return;
    active = activate;
    if (active) {
        Invalidate(&bounds, true);
        PostEvent(CDSEventRecord::Broadcast, CDSEventRecord::AppActivated, 0, 0);
    } else {
        PostEvent(CDSEventRecord::Broadcast, CDSEventRecord::AppDeactivated, 0, 0);
    }
}
// !FUNC 0x00429d00 END

// !FUNC 0x00429d60 BEGIN
/* 429D60-429D86 00026 */
ushort CDSApp::Run() {
    ushort result = CDSView_DoModal(NULL);
    SetActive(false);
    SetAttached(false);
    return result;
}
// !FUNC 0x00429d60 END

// !FUNC 0x00429f70 BEGIN
/* 429F70-429FFB 0008B */
void CDSApp::SyncKeyLatchAfterModal(const uchar* saved) {
    for (int i = KeyCount; i; ) {
        --i;
        if ((saved[i] & KeyDown) != (keyState[i] & KeyDown))
            QueueKeyEvent(saved[i] & KeyDown ? CDSEventRecord::KeyUp : CDSEventRecord::KeyDown,
                          static_cast<uchar>(i), false);
        if ((saved[i] & SystemKeyDown) != (keyState[i] & SystemKeyDown))
            QueueKeyEvent(saved[i] & SystemKeyDown ? CDSEventRecord::KeyUp : CDSEventRecord::KeyDown,
                          static_cast<uchar>(i), true);
    }
    memcpy(keyState, saved, sizeof(keyState));
}
// !FUNC 0x00429f70 END

// !FUNC 0x00429d90 BEGIN
/* 429D90-429DAD 0001D */
void CDSApp::ClearKeyBlocks() {
    for (int i = KeyCount; i; )
        keyState[--i] &= ~SuppressKeyDown;
}
// !FUNC 0x00429d90 END

// !FUNC 0x0042a000 BEGIN
/* 42A000-42A03C 0003C */
bool CDSApp::CDSView_OnKeyDown(uchar key, bool systemKey) {
    if (CDSView::CDSView_OnKeyDown(key, systemKey))
        return true;
    if (key == 'X' && systemKey) {
        EndModal(CDSEventRecord::Quit);
        return true;
    }
    return false;
}
// !FUNC 0x0042a000 END

// !FUNC 0x0042a550 BEGIN
/* 42A550-42A58D 0003D */
bool CDSApp::HandleBlitResult(HRESULT result) {
    if (result >= 0)
        return false;
    const HRESULT stillDrawing = 0x8876021c;
    const HRESULT surfaceLost = 0x887601c2;
    if (result != stillDrawing && result == surfaceLost && !CDSApp_RestoreLostSurfaces())
        Invalidate(&bounds, true);
    return true;
}
// !FUNC 0x0042a550 END

// !FUNC 0x0042a590 BEGIN
/* 42A590-42A5B9 00029 */
uchar CDSApp::TryLockBackBuffer() {
    uchar result = backBuffer.LockSurface();
    if (!result) {
        result = CDSApp_RestoreLostSurfaces();
        if (result)
            return backBuffer.LockSurface();
    }
    return result;
}
// !FUNC 0x0042a590 END

// !FUNC 0x0042add0 BEGIN
/* 42ADD0-42AE34 00064 */
void CDSApp::SetMouseIndex(uint index) {
    if (index == mouseIndex)
        return;
    pendingMouse.Clear();
    if (index) {
        pendingMouse.Reset(static_cast<CDSMouse*>(registeredResources.entries[index]));
        pendingMouse->AddRef();
    }
    mouseIndex = index;
}
// !FUNC 0x0042add0 END

// !FUNC 0x0042b8c0 BEGIN
/* 42B8C0-42B8D4 00014 */
void CDSApp::QueueDirtyRect(const RECT* area) {
    CDSApp_AddDirtyRectCoalesced(&pendingRects, area);
}
// !FUNC 0x0042b8c0 END

// !FUNC 0x0042bae0 BEGIN
/* 42BAE0-42BBD9 000F9 */
void CDSApp::FlushDirtyRects() {
    if (pendingRects.count || dirtyRects.count) {
        for (int i = dirtyRects.count; i; )
            QueueDirtyRect(&dirtyRects.entries[--i]);
        dirtyRects.count = 0;
        const DWORD wait = 0x1000000;
        if (windowed) {
            HRESULT result = primarySurface->Blt(
                &displayBounds, backBuffer.GetSurface(), 0, wait, 0);
            if (HandleBlitResult(result))
                return;
            pendingRects.count = 0;
        } else {
            int i = pendingRects.count;
            if (!i)
                return;
            do {
                CDSRect& area = pendingRects.entries[--i];
                if (!area.IsEmpty()) {
                    HRESULT result = primarySurface->Blt(
                        &area, backBuffer.GetSurface(), &area, wait, 0);
                    if (HandleBlitResult(result))
                        return;
                    area.right = area.left;
                }
            } while (i);
            pendingRects.count = 0;
        }
    }
}
// !FUNC 0x0042bae0 END

// !FUNC 0x0042bbe0 BEGIN
/* 42BBE0-42BBF5 00015 */
void CDSApp::FlushDirtyRectsIfFlagged() {
    if (primarySurface && flushDirtyRects)
        FlushDirtyRects();
}
// !FUNC 0x0042bbe0 END

// !FUNC 0x0042bc00 BEGIN
/* 42BC00-42BD63 00163 */
void CDSApp::RenderFrame() {
    if (!active) {
        pendingRects.count = 0;
        return;
    }
    flushDirtyRects = false;
    if (TryLockBackBuffer()) {
        flushDirtyRects = true;
        if (currentMouse)
            currentMouse->Erase();
        int count = pendingRects.count;
        for (int i = 0; i < count; ++i) {
            renderClip = pendingRects.entries[i];
            if (!renderClip.IsEmpty())
                Render();
        }
        if (currentMouse != pendingMouse) {
            if (currentMouse) {
                currentMouse->Deactivate();
                currentMouse.Clear();
            }
            currentMouse = static_cast<CDSMouse*>(pendingMouse);
            if (currentMouse) {
                currentMouse->AddRef();
                currentMouse->Activate();
            }
        }
        if (currentMouse)
            currentMouse->Draw();
        backBuffer.UnlockSurface();
    }
    renderClip = bounds;
    backBuffer.SetClip(renderClip);
    FlushDirtyRectsIfFlagged();
}
// !FUNC 0x0042bc00 END

// !FUNC 0x0042bd70 BEGIN
/* 42BD70-42BD9A 0002A */
void CDSApp::Invalidate(const RECT* rect, bool erase) {
    if (active && (erase || (viewFlags & Active)))
        QueueDirtyRect(rect ? rect : &bounds);
}
// !FUNC 0x0042bd70 END

// !FUNC 0x0042bda0 BEGIN
/* 42BDA0-42BE51 000B1 */
void CDSApp::FrameBody() {
    CDSApp_UpdateClock();
    IDSUpdated::Scheduler_PulseTasks();
    if (!CDSQueue::HasPendingEvent()) {
        WindowMessage message;
        while (PeekMessageW(&message, NULL, 0, 0, PM_REMOVE)) {
            TranslateMessage(&message);
            if (message.message == WM_QUIT) {
                PostEventIfPresent(modalView, CDSEventRecord::Command, CDSEventRecord::Quit, 0, 0);
                break;
            }
            DispatchMessageW(&message);
        }
    }
    RenderFrame();
}
// !FUNC 0x0042bda0 END

// !FUNC 0x0042be60 BEGIN
/* 42BE60-42BE86 00026 */
void CDSApp::PumpTick() {
    while (!CDSQueue::HasPendingEvent())
        FrameBody();
    CDSQueue::DispatchOneEvent();
}
// !FUNC 0x0042be60 END

// !FUNC 0x0042be90 BEGIN
/* 42BE90-42BEAB 0001B */
void CDSApp::PollEventsAndRunFrame() {
    if (CDSQueue::HasPendingEvent())
        PumpTick();
    FrameBody();
}
// !FUNC 0x0042be90 END

// !FUNC 0x0042f4b0 BEGIN
/* 42F4B0-42F522 00072 */
void CDSApp::AssignResourceIndexSlot(int index, CDSObject* resource) {
    int count = registeredResources.count;
    if (count <= index) {
        registeredResources.CDSPtrSlotVec_Resize(index + 1);
        for (int i = count; i <= index; ++i)
            registeredResources.entries[i] = 0;
    }
    if (registeredResources.entries[index])
        CDSSimpleException::CDSSimpleException_Throw(CDSException::RegistrationFailed, GameText::RegistrationFailed);
    registeredResources.entries[index] = resource;
    ++registeredResourceCount;
}
// !FUNC 0x0042f4b0 END

// !FUNC 0x0042a040 BEGIN
/* 42A040-42A06A 0002A */
void CDSApp::DirtyRectList::Construct(CDSRect* first, int length) {
    while (length--) {
        new (first) CDSRect(0, 0, 0, 0);
        ++first;
    }
}
// !FUNC 0x0042a040 END

// !FUNC 0x0042a070 BEGIN
/* 42A070-42A130 000C0 */
int CDSApp::DirtyRectList::Find(const CDSRect& area, Compare compare, int length) const {
    if (length == -1)
        length = capacity;
    if (!compare) {
        for (int i = 0; i < length; ++i) {
            const CDSRect& item = entries[i];
            if (item.left == area.left && item.top == area.top &&
                item.right == area.right && item.bottom == area.bottom)
                return i;
        }
        return -1;
    }
    int first = 0;
    int last = length - 1;
    int found = 0;
    while (first <= last) {
        int middle = (first + last) >> 1;
        int order = compare(entries + middle, &area);
        if (order >= 0) {
            last = middle - 1;
            if (order == 0)
                found = 1;
        } else {
            first = middle + 1;
        }
    }
    return found ? first : -1 - first;
}
// !FUNC 0x0042a070 END

// !FUNC 0x0042a130 BEGIN
/* 42A130-42A1B6 00086 */
void CDSApp::DirtyRectList::Move(CDSRect* destination, const CDSRect* source, int length) {
    if (destination < source) {
        for (int i = 0; i < length; ++i)
            destination[i] = source[i];
    } else {
        for (int i = length - 1; i >= 0; --i)
            destination[i] = source[i];
    }
}
// !FUNC 0x0042a130 END

// !FUNC 0x0042a910 BEGIN
/* 42A910-42A971 00061 */
void CDSApp::DirtyRectList::Resize(int length) {
    if (length > capacity) {
        entries = static_cast<CDSRect*>(dsAllocator.Reallocate(entries, length * sizeof(CDSRect)));
        Construct(entries + capacity, length - capacity);
        capacity = length;
    } else if (length < capacity) {
        entries = static_cast<CDSRect*>(dsAllocator.Reallocate(entries, length * sizeof(CDSRect)));
        capacity = length;
    }
}
// !FUNC 0x0042a910 END

// !FUNC 0x0042a980 BEGIN
/* 42A980-42A9BB 0003B */
void CDSApp::DirtyRectList::EnsureCapacity(int length) {
    if (capacity < length) {
        if (!growth)
            CDSSimpleException::CDSSimpleException_Throw(CDSException::CollectionError, GameText::CannotAddItem);
        Resize((static_cast<uint>(length) / growth + 1) * growth);
    }
}
// !FUNC 0x0042a980 END

// !FUNC 0x0042ac20 BEGIN
/* 42AC20-42AC7E 0005E */
int CDSApp::DirtyRectList::InsertAt(const CDSRect& area, int index) {
    EnsureCapacity(count + 1);
    if (count - index)
        Move(&entries[index + 1], &entries[index], count - index);
    entries[index] = area;
    ++count;
    return index;
}
// !FUNC 0x0042ac20 END

// !FUNC 0x0042ae40 BEGIN
/* 42AE40-42AE4F 0000F */
// Generated from the inline DirtyRectList destructor.
// !FUNC 0x0042ae40 END

// !FUNC 0x0042ae50 BEGIN
/* 42AE50-42AEFA 000AA */
int CDSApp::DirtyRectList::Insert(const CDSRect& area, Compare compare, bool allowDuplicates) {
    int index;
    if (!allowDuplicates || compare)
        index = Find(area, compare, count);
    if (!compare) {
        if (allowDuplicates || index < 0) {
            EnsureCapacity(count + 1);
            entries[count] = area;
            return count++;
        }
    } else if (index < 0 || allowDuplicates) {
        return InsertAt(area, index < 0 ? -1 - index : index);
    }
    return -1;
}
// !FUNC 0x0042ae50 END

// !FUNC 0x00446550 BEGIN
/* 446550-4465A6 00056 */
void CDSApp::InitAlphaBlendLut() {
    alphaBlendTable = dsAllocator.Allocate(
        511 * 256 * sizeof(short));
    short* table = static_cast<short*>(alphaBlendTable);
    for (int delta = -255; delta < 256; ++delta)
        for (int alpha = 0; alpha < 256; ++alpha)
            *table++ = static_cast<short>(alpha * delta / 255);
}
// !FUNC 0x00446550 END

// !FUNC 0x00429880 BEGIN
/* 429880-4298A4 00024 */
// Emitted from CDSRect::Area while merging overlapping dirty rectangles.
// !FUNC 0x00429880 END

// !FUNC 0x00429990 BEGIN
/* 429990-429A3D 000AD */
void CDSApp::InitDirectDraw() {
    if (windowed) {
        uint desktopWidth = GetSystemMetrics(0);
        uint desktopHeight = GetSystemMetrics(1);
        uint width = bounds.right - bounds.left;
        uint height = bounds.bottom - bounds.top;
        if (desktopWidth < width || desktopHeight < height)
            CDSDirectXException::CDSDirectXException_ThrowFromHresult(0, 0x88760078);
        SetWindowPos(mainWindow, reinterpret_cast<HWND>(-2),
            (desktopWidth - width) / 2, (desktopHeight - height) / 2, width, height, 0x40);
    }
    HRESULT result = DirectDrawCreate(0, &directDraw, 0);
    if (result >= 0) {
        if (windowed)
            result = directDraw->vtable->SetCooperativeLevel(directDraw, mainWindow, 8);
        else
            result = directDraw->vtable->SetCooperativeLevel(directDraw, mainWindow, 0x11);
    }
    if (result < 0)
        CDSDirectXException::CDSDirectXException_ThrowFromHresult(0, result);
}
// !FUNC 0x00429990 END

// !FUNC 0x00429a80 BEGIN
/* 429A80-429AE9 00069 */
void CDSApp::UpdateDisplayBounds() {
    if (windowed) {
        GetClientRect(mainWindow, &displayBounds);
        ClientToScreen(mainWindow, &displayBounds.left);
        ClientToScreen(mainWindow, &displayBounds.right);
    } else {
        displayBounds = bounds;
    }
}
// !FUNC 0x00429a80 END

// !FUNC 0x00429af0 BEGIN
/* 429AF0-429B81 00091 */
DrawSurface* CDSApp::CreateSurface(int width, int height, int caps) {
    DrawSurfaceDesc desc;
    memset(&desc, 0, sizeof(desc));
    desc.size = sizeof(desc);
    if (width != -1) {
        desc.flags |= DDSD_WIDTH;
        desc.width = width;
    }
    if (height != -1) {
        desc.flags |= DDSD_HEIGHT;
        desc.height = height;
    }
    if (caps != -1) {
        desc.flags |= DDSD_CAPS;
        desc.caps = caps;
    }
    DrawSurface* surface = 0;
    HRESULT result = directDraw->vtable->CreateSurface(directDraw, &desc, &surface, 0);
    if (result < 0)
        CDSDirectXException::CDSDirectXException_ThrowFromHresult(0, result);
    return surface;
}
// !FUNC 0x00429af0 END

// !FUNC 0x00429b90 BEGIN
/* 429B90-429BB0 00020 */
void CDSApp::ReleaseDirectDraw() {
    ReleaseSurfaces();
    if (directDraw) {
        directDraw->vtable->Release(directDraw);
        directDraw = 0;
    }
}
// !FUNC 0x00429b90 END

// !FUNC 0x00429bb0 BEGIN
/* 429BB0-429BCB 0001B */
void CDSApp::OnDestroy() {
    ClearAllChildren();
    sound.StopAllAndReleaseCom();
    ReleaseDirectDraw();
}
// !FUNC 0x00429bb0 END

// !FUNC 0x00429c00 BEGIN
/* 429C00-429CB6 000B6 */
LRESULT __stdcall CDSApp::WindowProc(HWND window, UINT message, WPARAM wParam, LPARAM lParam) {
    CDSApp* app = dsApp;
    if (app) {
        try {
            if (app->WndProcDispatch(message, wParam, lParam))
                return DefWindowProcW(window, message, wParam, lParam);
            return 0;
        } catch (CDSException* error) {
            error->ReleaseObject();
        }
    }
    return 1;
}
// !FUNC 0x00429c00 END

// !FUNC 0x00429cc0 BEGIN
/* 429CC0-429CF9 00039 */
void CDSApp::QueueKeyEvent(ushort category, uchar key, bool systemKey) {
    CDSEventRecord event;
    event.keyboard.key = key;
    event.category = category;
    event.keyboard.systemKey = systemKey;
    PostEvent(&event);
}
// !FUNC 0x00429cc0 END

// !FUNC 0x0042a210 BEGIN
/* 42A210-42A324 00114 */
void CDSApp::OnCreate() {
    CDSApp_PreCreateHook();
    WNDCLASSEXW windowClass;
    windowClass.cbSize = sizeof(windowClass);
    windowClass.style = 0;
    windowClass.lpfnWndProc = WindowProc;
    windowClass.cbClsExtra = 0;
    windowClass.cbWndExtra = 0;
    windowClass.hInstance = appInstance;
    windowClass.hIcon = 0;
    windowClass.hCursor = 0;
    windowClass.hbrBackground = GetStockObject(4);
    windowClass.lpszMenuName = 0;
    if (applicationName.Data())
        windowClass.lpszClassName = applicationName.Data();
    else
        windowClass.lpszClassName = emptyAppText;
    windowClass.hIconSm = 0;
    if (!RegisterClassExW(&windowClass))
        CDSApiException::CDSApiException_ThrowFromGetLastError();

    int height = bounds.bottom - bounds.top;
    int width = bounds.right - bounds.left;
    mainWindow = CreateWindowExW(0, WindowClassName(), WindowClassName(), 0x80000000,
                                  0, 0, width, height, 0, 0, appInstance, 0);
    if (!mainWindow)
        CDSApiException::CDSApiException_ThrowFromGetLastError();
    SetFocus(mainWindow);
    InitDirectDraw();
    sound.InitPrimary(mainWindow, 2, 22050, 16);
    CDSApp_InitClock();
    SetAttached(true);
    SetActive(true);
}
// !FUNC 0x0042a210 END

// !FUNC 0x0042a330 BEGIN
/* 42A330-42A4F5 001C5 */
void CDSApp::ResizeClientAndDisplayMode(int width, int height, int format, bool allowFallback, bool) {
    ReleaseSurfaces();
    SetSize(width, height);
    UpdateDisplayBounds();
    requestedFormat = format;
    HRESULT result;
    if (!windowed) {
        if (allowFallback) {
            int formats[] = {6, 5, 4};
            int i = 0;
            while (formats[i] != format)
                ++i;
            result = 0x88760078;
            while (result < 0 && i < 3) {
                result = directDraw->vtable->SetDisplayMode(directDraw, width, height,
                                                           imageBitsPerPixel[formats[i++]]);
            }
            displayFormat = formats[i - 1];
        } else {
            uint bitsPerPixel = imageBitsPerPixel[format];
            result = directDraw->vtable->SetDisplayMode(directDraw, width, height, bitsPerPixel);
            displayFormat = format;
        }
        if (result >= 0)
            primarySurface = CreateSurface(-1, -1, 0x200);
    } else {
        displayFormat = format;
        primarySurface = CreateSurface(-1, -1, 0x200);
        DrawClipper* clipper = 0;
        result = directDraw->vtable->CreateClipper(directDraw, 0, &clipper, 0);
        if (result >= 0) {
            result = clipper->vtable->SetHWnd(clipper, 0, mainWindow);
            if (result >= 0)
                result = primarySurface->SetClipper(clipper);
            clipper->vtable->Release(clipper);
        }
    }
    if (result < 0)
        CDSDirectXException::CDSDirectXException_ThrowFromHresult(0, result);
    backBuffer.RebuildSurface();
    renderClip = bounds;
    screenBounds = bounds;
    Invalidate(&bounds, true);
}
// !FUNC 0x0042a330 END

// !FUNC 0x0042a500 BEGIN
/* 42A500-42A54E 0004E */
void CDSApp::SetWindowed(bool enabled) {
    if (windowed != enabled) {
        int format = requestedFormat;
        ReleaseDirectDraw();
        windowed = enabled;
        InitDirectDraw();
        if (format != 7) {
            CDSImage::Point size(bounds.right - bounds.left, bounds.bottom - bounds.top);
            ResizeClientAndDisplayMode(size.x, size.y, format, true, true);
        }
    }
}
// !FUNC 0x0042a500 END

// !FUNC 0x0042a5c0 BEGIN
/* 42A5C0-42A65D 0009D */
void CDSApp::QueueMouseEvent(ushort category, ushort buttons, LPARAM coordinates) {
    if (!active)
        return;
    int x = GET_X_LPARAM(coordinates);
    int y = GET_Y_LPARAM(coordinates);
    if (windowed) {
        x = x * Width() / (displayBounds.right - displayBounds.left);
        y = y * Height() / (displayBounds.bottom - displayBounds.top);
    }
    CDSEventRecord event;
    queuedMousePosition.Set(x, y);
    memcpy(event.mouse, queuedMousePosition.coordinates, sizeof(event.mouse));
    event.category = category;
    event.buttons = buttons;
    PostEvent(&event);
}
// !FUNC 0x0042a5c0 END

// !FUNC 0x0042a660 BEGIN
/* 42A660-42A904 002A4 */
int CDSApp::WndProcDispatch(uint message, WPARAM wParam, LPARAM lParam) {
    const int modifiers = MK_SHIFT | MK_CONTROL;
    switch (message) {
    case WM_CLOSE:
        if (modalView)
            modalView->PostEvent(CDSEventRecord::Command, CDSEventRecord::Quit, 0, 0);
        return false;
    case WM_DESTROY:
        OnDestroy();
        mainWindow = NULL;
        PostQuitMessage(0);
        return false;
    case WM_ACTIVATEAPP:
        OnActivateApp(static_cast<ushort>(wParam) != 0);
        break;
    case WM_PAINT:
        if (active)
            Invalidate(&bounds, true);
        break;
    case WM_SETCURSOR:
        SetCursor(NULL);
        break;
    case WM_KEYDOWN:
        QueueKeyEvent(CDSEventRecord::KeyDown, static_cast<uchar>(wParam), false);
        break;
    case WM_CHAR:
        QueueKeyEvent(CDSEventRecord::Character, static_cast<uchar>(wParam), false);
        break;
    case WM_KEYUP:
        QueueKeyEvent(CDSEventRecord::KeyUp, static_cast<uchar>(wParam), false);
        break;
    case WM_SYSKEYDOWN:
        QueueKeyEvent(CDSEventRecord::KeyDown, static_cast<uchar>(wParam), true);
        break;
    case WM_SYSKEYUP:
        if (static_cast<uchar>(wParam) == VK_RETURN)
            SetWindowed(!windowed);
        else
            QueueKeyEvent(CDSEventRecord::KeyUp, static_cast<uchar>(wParam), true);
        break;
    case WM_MOUSEMOVE:
        QueueMouseEvent(CDSEventRecord::MouseMove, 0, lParam);
        break;
    case WM_RBUTTONDOWN:
        QueueMouseEvent(CDSEventRecord::MouseDown, (wParam & modifiers) | MK_RBUTTON, lParam);
        return false;
    case WM_LBUTTONDOWN:
        QueueMouseEvent(CDSEventRecord::MouseDown, (wParam & modifiers) | MK_LBUTTON, lParam);
        return false;
    case WM_RBUTTONUP:
        QueueMouseEvent(CDSEventRecord::MouseUp, (wParam & modifiers) | MK_RBUTTON, lParam);
        return false;
    case WM_LBUTTONUP:
        QueueMouseEvent(CDSEventRecord::MouseUp, (wParam & modifiers) | MK_LBUTTON, lParam);
        return false;
    case WM_LBUTTONDBLCLK:
        QueueMouseEvent(CDSEventRecord::DoubleClick, (wParam & modifiers) | MK_LBUTTON, lParam);
        return false;
    case WM_RBUTTONDBLCLK:
        QueueMouseEvent(CDSEventRecord::DoubleClick, (wParam & modifiers) | MK_RBUTTON, lParam);
        return false;
    }
    return true;
}
// !FUNC 0x0042a660 END

// !FUNC 0x00403510 BEGIN
/* 403510-403517 00007 */
// Generated by VC8 from the virtual destructor.
// !FUNC 0x00403510 END
