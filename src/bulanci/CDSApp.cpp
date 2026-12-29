#include "CDSApp.h"
#include "CDSAllocator.h"
#include "CDSPtrSlotVec.h"
#include "CDSQueue.h"
#include "CBulanci.h"
#include "CDSSimpleException.h"
#include "CDSApiException.h"
#include "CDSDirectXException.h"
#include "CDSClassRegistry.h"
#include "CDSFileStream.h"
#include "CDSRasterBlit.h"
#include <limits.h>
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

ClassRegEntry dsAppClass(CDSApp::ClassId, &viewClass, CDSApp::CreateObject);

int CDSApp::AppMain(HINSTANCE instance, const wchar_t* commandLine, ClassRegEntry* appClass) {
    CoInitialize(NULL);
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
            CDSFileStream stream(path, IDSStream::Write | IDSStream::Truncate);
            stream.WriteLine(message, appLineBreak);
        } catch (CDSException* nested) {
            nested->ReleaseObject();
        }
        if (dsApp) {
            MessageBoxW(mainWindow, message, appName.Data() ? appName.Data() : emptyAppText,
                        MB_TASKMODAL | MB_ICONERROR);
            dsApp->ReleaseObject();
        }
        error->ReleaseObject();
    }
    CoUninitialize();
    return 0;
}

uint CDSApp::GetCursor(const int*) {
    return 0;
}

void CDSApp::CDSView_DispatchEvent(CDSEventRecord* event) {
    if (event->category & CDSEventRecord::MouseEvents) {
        memcpy(mousePosition.coordinates, event->mouse, sizeof(event->mouse));
        if (event->category & CDSEventRecord::MouseMove) {
            if (modalView)
                modalView->UpdateInputChainOnMouseMove();
            if (!mouseOverView)
                return;
            if (mouseOverView->AcceptsEvent(CDSEventRecord::MouseMove))
                mouseOverView->OnMouseMove(event->mouse);
        }
        if (!mouseOverView)
            return;
        if (event->category & CDSEventRecord::MouseDown) {
            for (CDSView* target = mouseOverView; target; target = target->GetParent()) {
                if (target->AcceptsEvent(CDSEventRecord::MouseDown)) {
                    target->OnMouseDown(event->mouse, event->buttons);
                    break;
                }
            }
        }
        if (event->category & CDSEventRecord::MouseUp) {
            for (CDSView* target = mouseOverView; target; target = target->GetParent()) {
                if (target->AcceptsEvent(CDSEventRecord::MouseUp)) {
                    target->OnMouseUp(event->mouse, event->buttons);
                    break;
                }
            }
        }
        if (event->category & CDSEventRecord::DoubleClick) {
            for (CDSView* target = mouseOverView; target; target = target->GetParent()) {
                if (target->AcceptsEvent(CDSEventRecord::DoubleClick)) {
                    target->OnDoubleClick(event->mouse, event->buttons);
                    break;
                }
            }
        }
    } else if ((event->category & CDSEventRecord::KeyboardEvents) && modalView &&
               modalView->AcceptsEvent(event->category)) {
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

CDSApp::CDSApp() : displayBounds(0, 0, 0, 0) {}

void* __cdecl CDSApp::CreateObject() {
    return new CDSApp;
}

ClassRegEntry* CDSApp::GetObjectClassTable() {
    return &dsAppClass;
}

CDSApp::~CDSApp() {
    try {
        BulanciRegistry::Key key(HKEY_LOCAL_MACHINE, registryPath, KEY_ALL_ACCESS);
        key.WriteDword(windowedValueName, windowed);
    } catch (CDSException* error) {
        error->ReleaseObject();
    }
    CDSApp_FreeAlphaBlendLut();
    mouseOverView = NULL;
    dsApp = NULL;
}

void CDSApp::ReleaseObject() {
    if (mainWindow)
        DestroyWindow(mainWindow);
    SetMouseIndex(0);
    ReleaseResourceIndexSlots();
    delete this;
}

void CDSApp::CDSApp_InitClock() {
    startMilliseconds = timeGetTime();
    elapsedMilliseconds = 0;
}

void CDSApp::CDSApp_UpdateClock() {
    elapsedMilliseconds = timeGetTime() - startMilliseconds;
}

void CDSApp::ReleaseResourceIndexSlots() {
    if (registeredResourceCount) {
        for (uint i = registeredResources.count; i != 0; ) {
            --i;
            if (registeredResources.entries[i]) {
                CDSObject* resource = static_cast<CDSObject*>(registeredResources.entries[i]);
                resource->ReleaseObject();
                registeredResources.entries[i] = NULL;
            }
        }
        registeredResources.CDSPtrSlotVec_Resize(0);
        registeredResourceCount = 0;
    }
}

void CDSApp::CDSApp_FillPCMWaveFormat(tWAVEFORMATEX* format, ushort channels, uint rate, ushort bits) {
    format->wFormatTag = WAVE_FORMAT_PCM;
    format->nChannels = channels;
    format->nSamplesPerSec = rate;
    format->wBitsPerSample = bits;
    format->nBlockAlign = static_cast<WORD>(channels * bits / CHAR_BIT);
    format->nAvgBytesPerSec = rate * format->nBlockAlign;
    format->cbSize = 0;
}

void CDSApp::CDSApp_FreeAlphaBlendLut() {
    if (alphaBlendTable) {
        dsAllocator.Free(alphaBlendTable);
        alphaBlendTable = NULL;
    }
}

void CDSApp::CDSApp_PreCreateHook() {}

uchar CDSApp::CDSApp_RestoreLostSurfaces() {
    return SUCCEEDED(primarySurface->Restore()) && backBuffer.RestoreSurface();
}

CDSApp::CDSApp(const wchar_t* name, const wchar_t* registryKey)
    : applicationName(name), registryPath(registryKey), displayBounds(0, 0, 0, 0) {
    appInstance = NULL;
    mainWindow = NULL;
    directDraw = NULL;
    primarySurface = NULL;
    dsApp = this;
    mouseOverView = this;
    appActive = true;
    canPresent = true;
    windowed = false;
    reserved = 0;
    mouseIndex = 0;
    memset(keyState, 0, sizeof(keyState));
    viewFlags |= MouseOver;
    EnableOptions(AppOptions);
    displayFormat = CDSRasterBlit::InvalidFormat;
    requestedFormat = CDSRasterBlit::InvalidFormat;
    EnableEvents(CDSEventRecord::AllEvents);
    InitAlphaBlendLut();
    try {
        BulanciRegistry::Key key;
        key.Open(HKEY_LOCAL_MACHINE, registryPath, KEY_READ);
        windowed = key.ReadDword(windowedValueName) != 0;
    } catch (CDSException* error) {
        error->ReleaseObject();
    }
}

void CDSApp::CDSApp_AddDirtyRectCoalesced(DirtyRectList* list, const RECT* area) {
    CDSRect clipped(area->left, area->top, area->right, area->bottom);
    clipped.Intersect(bounds);
    if (clipped.IsEmpty())
        return;

    int bestMatch = -1;
    int freeSlot = -1;
    uint leastExtraArea = UINT_MAX;
    const uint clippedArea = clipped.Area();
    for (int i = list->count; i; ) {
        CDSRect& rect = (*list)[--i];
        if (!rect.IsEmpty()) {
            if (rect == clipped || rect.Contains(clipped))
                return;
            if (clipped.Contains(rect)) {
                rect.SetEmpty();
                continue;
            }

            CDSRect overlap(0, 0, 0, 0);
            overlap = rect;
            overlap.Intersect(clipped);
            if (!overlap.IsEmpty()) {
                CDSRect combined(0, 0, 0, 0);
                combined = rect;
                combined.Union(clipped);
                uint extraArea = combined.Area() + overlap.Area() - rect.Area() - clippedArea;
                if (extraArea < leastExtraArea) {
                    leastExtraArea = extraArea;
                    bestMatch = i;
                }
            }
        } else {
            freeSlot = i;
        }
    }

    if (bestMatch >= 0) {
        CDSRect& rect = (*list)[bestMatch];
        bool merge = leastExtraArea <= DirtyRectList::MaxExtraPixels;
        if (!merge) {
            CDSRect combined(static_cast<const RECT&>(rect));
            combined.Union(clipped);
            merge = leastExtraArea * 100 / combined.Area() < DirtyRectList::MaxExtraPercent;
        }
        if (merge) {
            clipped.Union(rect);
            rect.SetEmpty();
            CDSApp_AddDirtyRectCoalesced(list, &clipped);
            return;
        }
    }

    if (freeSlot >= 0)
        (*list)[freeSlot] = clipped;
    else
        list->Insert(clipped, NULL, true);
}

void CDSApp::CDSApp_AddDirtyRect(const RECT* area) {
    CDSApp_AddDirtyRectCoalesced(&surfaceChanges, area);
}

void CDSApp::ReleaseSurfaces() {
    backBuffer.ReleaseSurface();
    if (primarySurface)
        primarySurface->Release();
    primarySurface = NULL;
    displayFormat = CDSRasterBlit::InvalidFormat;
    requestedFormat = CDSRasterBlit::InvalidFormat;
}

void CDSApp::OnActivateApp(bool activate) {
    if (activate == appActive)
        return;
    appActive = activate;
    if (appActive) {
        Invalidate(&bounds, true);
        PostEvent(CDSEventRecord::Broadcast, CDSEventRecord::AppActivated, 0, 0);
    } else {
        PostEvent(CDSEventRecord::Broadcast, CDSEventRecord::AppDeactivated, 0, 0);
    }
}

ushort CDSApp::Run() {
    ushort result = CDSView_DoModal(NULL);
    SetActive(false);
    SetAttached(false);
    return result;
}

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

void CDSApp::ClearKeyBlocks() {
    for (int i = KeyCount; i; )
        keyState[--i] &= ~SuppressKeyDown;
}

bool CDSApp::CDSView_OnKeyDown(uchar key, bool systemKey) {
    if (CDSView::CDSView_OnKeyDown(key, systemKey))
        return true;
    if (key == 'X' && systemKey) {
        EndModal(CDSEventRecord::Quit);
        return true;
    }
    return false;
}

bool CDSApp::HandleBlitResult(HRESULT result) {
    if (SUCCEEDED(result))
        return false;
    if (result != DDERR_WASSTILLDRAWING && result == DDERR_SURFACELOST && !CDSApp_RestoreLostSurfaces())
        Invalidate(&bounds, true);
    return true;
}

uchar CDSApp::TryLockBackBuffer() {
    uchar result = backBuffer.LockSurface();
    if (!result) {
        result = CDSApp_RestoreLostSurfaces();
        if (result)
            return backBuffer.LockSurface();
    }
    return result;
}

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

void CDSApp::QueueDirtyRect(const RECT* area) {
    CDSApp_AddDirtyRectCoalesced(&pendingRedraws, area);
}

void CDSApp::FlushDirtyRects() {
    if (pendingRedraws.count || surfaceChanges.count) {
        for (int i = surfaceChanges.count; i; )
            QueueDirtyRect(&surfaceChanges[--i]);
        surfaceChanges.Clear();
        if (windowed) {
            HRESULT result = primarySurface->Blt(
                &displayBounds, backBuffer.GetSurface(), NULL, DDBLT_WAIT, NULL);
            if (HandleBlitResult(result))
                return;
            pendingRedraws.Clear();
        } else {
            int i = pendingRedraws.count;
            if (!i)
                return;
            do {
                CDSRect& area = pendingRedraws[--i];
                if (!area.IsEmpty()) {
                    HRESULT result = primarySurface->Blt(
                        &area, backBuffer.GetSurface(), &area, DDBLT_WAIT, NULL);
                    if (HandleBlitResult(result))
                        return;
                    area.SetEmpty();
                }
            } while (i);
            pendingRedraws.Clear();
        }
    }
}

void CDSApp::FlushDirtyRectsIfFlagged() {
    if (primarySurface && canPresent)
        FlushDirtyRects();
}

void CDSApp::RenderFrame() {
    if (!appActive) {
        pendingRedraws.Clear();
        return;
    }
    canPresent = false;
    if (TryLockBackBuffer()) {
        canPresent = true;
        if (currentMouse)
            currentMouse->Erase();
        int count = pendingRedraws.count;
        for (int i = 0; i < count; ++i) {
            renderClip = pendingRedraws[i];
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

void CDSApp::Invalidate(const RECT* rect, bool erase) {
    if (appActive && (erase || (viewFlags & Active)))
        QueueDirtyRect(rect ? rect : &bounds);
}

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

void CDSApp::PumpTick() {
    while (!CDSQueue::HasPendingEvent())
        FrameBody();
    CDSQueue::DispatchOneEvent();
}

void CDSApp::PollEventsAndRunFrame() {
    if (CDSQueue::HasPendingEvent())
        PumpTick();
    FrameBody();
}

void CDSApp::AssignResourceIndexSlot(int index, CDSObject* resource) {
    int count = registeredResources.Capacity();
    if (count <= index) {
        registeredResources.CDSPtrSlotVec_Resize(index + 1);
        for (int i = count; i <= index; ++i)
            registeredResources.entries[i] = NULL;
    }
    if (registeredResources.entries[index])
        CDSSimpleException::CDSSimpleException_Throw(CDSException::RegistrationFailed, GameText::RegistrationFailed);
    registeredResources.entries[index] = resource;
    ++registeredResourceCount;
}

void CDSApp::DirtyRectList::Construct(CDSRect* first, int length) {
    while (length--) {
        new (first) CDSRect(0, 0, 0, 0);
        ++first;
    }
}

int CDSApp::DirtyRectList::Find(const CDSRect& area, Compare compare, int length) const {
    if (length == -1)
        length = capacity;
    if (!compare) {
        for (int i = 0; i < length; ++i) {
            const CDSRect& item = entries[i];
            if (item == area)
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

void CDSApp::DirtyRectList::Move(CDSRect* destination, const CDSRect* source, int length) {
    if (destination < source) {
        for (int i = 0; i < length; ++i)
            destination[i] = source[i];
    } else {
        for (int i = length - 1; i >= 0; --i)
            destination[i] = source[i];
    }
}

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

void CDSApp::DirtyRectList::EnsureCapacity(int length) {
    if (capacity < length) {
        if (!growth)
            CDSSimpleException::CDSSimpleException_Throw(CDSException::CollectionError, GameText::CannotAddItem);
        Resize((static_cast<uint>(length) / growth + 1) * growth);
    }
}

int CDSApp::DirtyRectList::InsertAt(const CDSRect& area, int index) {
    EnsureCapacity(count + 1);
    if (count - index)
        Move(&entries[index + 1], &entries[index], count - index);
    entries[index] = area;
    ++count;
    return index;
}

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

void CDSApp::InitAlphaBlendLut() {
    const int channelLevels = UCHAR_MAX + 1;
    const int deltaCount = UCHAR_MAX * 2 + 1;
    alphaBlendTable = dsAllocator.Allocate(deltaCount * channelLevels * sizeof(short));
    short* table = static_cast<short*>(alphaBlendTable);
    for (int delta = -UCHAR_MAX; delta < channelLevels; ++delta)
        for (int alpha = 0; alpha < channelLevels; ++alpha)
            *table++ = static_cast<short>(alpha * delta / UCHAR_MAX);
}

void CDSApp::InitDirectDraw() {
    if (windowed) {
        uint desktopWidth = GetSystemMetrics(SM_CXSCREEN);
        uint desktopHeight = GetSystemMetrics(SM_CYSCREEN);
        uint width = Width();
        uint height = Height();
        if (desktopWidth < width || desktopHeight < height)
            CDSDirectXException::CDSDirectXException_ThrowFromHresult(
                CDSDirectXException::DirectDraw, DDERR_INVALIDMODE);
        SetWindowPos(mainWindow, HWND_NOTOPMOST,
            (desktopWidth - width) / 2, (desktopHeight - height) / 2, width, height, SWP_SHOWWINDOW);
    }
    HRESULT result = DirectDrawCreate(NULL, &directDraw, NULL);
    if (SUCCEEDED(result)) {
        if (windowed)
            result = directDraw->vtable->SetCooperativeLevel(directDraw, mainWindow, DDSCL_NORMAL);
        else
            result = directDraw->vtable->SetCooperativeLevel(
                directDraw, mainWindow, DDSCL_EXCLUSIVE | DDSCL_FULLSCREEN);
    }
    if (FAILED(result))
        CDSDirectXException::CDSDirectXException_ThrowFromHresult(CDSDirectXException::DirectDraw, result);
}

void CDSApp::UpdateDisplayBounds() {
    if (windowed) {
        GetClientRect(mainWindow, &displayBounds);
        ClientToScreen(mainWindow, &displayBounds.left);
        ClientToScreen(mainWindow, &displayBounds.right);
    } else {
        displayBounds = bounds;
    }
}

DrawSurface* CDSApp::CreateSurface(int width, int height, int caps) {
    DrawSurfaceDesc desc;
    memset(&desc, 0, sizeof(desc));
    desc.size = sizeof(desc);
    if (width != SurfaceDefault) {
        desc.flags |= DDSD_WIDTH;
        desc.width = width;
    }
    if (height != SurfaceDefault) {
        desc.flags |= DDSD_HEIGHT;
        desc.height = height;
    }
    if (caps != SurfaceDefault) {
        desc.flags |= DDSD_CAPS;
        desc.caps = caps;
    }
    DrawSurface* surface = NULL;
    HRESULT result = directDraw->vtable->CreateSurface(directDraw, &desc, &surface, NULL);
    if (FAILED(result))
        CDSDirectXException::CDSDirectXException_ThrowFromHresult(CDSDirectXException::DirectDraw, result);
    return surface;
}

void CDSApp::ReleaseDirectDraw() {
    ReleaseSurfaces();
    if (directDraw) {
        directDraw->vtable->Release(directDraw);
        directDraw = NULL;
    }
}

void CDSApp::OnDestroy() {
    ClearAllChildren();
    sound.StopAllAndReleaseCom();
    ReleaseDirectDraw();
}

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

void CDSApp::QueueKeyEvent(ushort category, uchar key, bool systemKey) {
    CDSEventRecord event;
    event.keyboard.key = key;
    event.category = category;
    event.keyboard.systemKey = systemKey;
    PostEvent(&event);
}

void CDSApp::OnCreate() {
    CDSApp_PreCreateHook();
    WNDCLASSEXW windowClass;
    windowClass.cbSize = sizeof(windowClass);
    windowClass.style = 0;
    windowClass.lpfnWndProc = WindowProc;
    windowClass.cbClsExtra = 0;
    windowClass.cbWndExtra = 0;
    windowClass.hInstance = appInstance;
    windowClass.hIcon = NULL;
    windowClass.hCursor = NULL;
    windowClass.hbrBackground = GetStockObject(BLACK_BRUSH);
    windowClass.lpszMenuName = NULL;
    if (applicationName.Data())
        windowClass.lpszClassName = applicationName.Data();
    else
        windowClass.lpszClassName = emptyAppText;
    windowClass.hIconSm = NULL;
    if (!RegisterClassExW(&windowClass))
        CDSApiException::CDSApiException_ThrowFromGetLastError();

    int height = Height();
    int width = Width();
    mainWindow = CreateWindowExW(0, WindowClassName(), WindowClassName(), WS_POPUP,
                                 0, 0, width, height, NULL, NULL, appInstance, NULL);
    if (!mainWindow)
        CDSApiException::CDSApiException_ThrowFromGetLastError();
    SetFocus(mainWindow);
    InitDirectDraw();
    sound.InitPrimary(mainWindow, Stereo, SampleRate, BitsPerSample);
    CDSApp_InitClock();
    SetAttached(true);
    SetActive(true);
}

void CDSApp::ResizeClientAndDisplayMode(int width, int height, int format, bool allowFallback, bool) {
    ReleaseSurfaces();
    SetSize(width, height);
    UpdateDisplayBounds();
    requestedFormat = format;
    HRESULT result;
    if (!windowed) {
        if (allowFallback) {
            const int formats[] = {CDSRasterBlit::BGRA32, CDSRasterBlit::BGR24, CDSRasterBlit::RGB565};
            const int formatCount = sizeof(formats) / sizeof(formats[0]);
            int i = 0;
            while (formats[i] != format)
                ++i;
            result = DDERR_INVALIDMODE;
            while (FAILED(result) && i < formatCount) {
                result = directDraw->vtable->SetDisplayMode(directDraw, width, height,
                                                           imageBitsPerPixel[formats[i++]]);
            }
            displayFormat = formats[i - 1];
        } else {
            uint bitsPerPixel = imageBitsPerPixel[format];
            result = directDraw->vtable->SetDisplayMode(directDraw, width, height, bitsPerPixel);
            displayFormat = format;
        }
        if (SUCCEEDED(result))
            primarySurface = CreateSurface(SurfaceDefault, SurfaceDefault, DDSCAPS_PRIMARYSURFACE);
    } else {
        displayFormat = format;
        primarySurface = CreateSurface(SurfaceDefault, SurfaceDefault, DDSCAPS_PRIMARYSURFACE);
        DrawClipper* clipper = NULL;
        result = directDraw->vtable->CreateClipper(directDraw, 0, &clipper, NULL);
        if (SUCCEEDED(result)) {
            result = clipper->vtable->SetHWnd(clipper, 0, mainWindow);
            if (SUCCEEDED(result))
                result = primarySurface->SetClipper(clipper);
            clipper->vtable->Release(clipper);
        }
    }
    if (FAILED(result))
        CDSDirectXException::CDSDirectXException_ThrowFromHresult(CDSDirectXException::DirectDraw, result);
    backBuffer.RebuildSurface();
    renderClip = bounds;
    screenBounds = bounds;
    Invalidate(&bounds, true);
}

void CDSApp::SetWindowed(bool enabled) {
    if (windowed != enabled) {
        int format = requestedFormat;
        ReleaseDirectDraw();
        windowed = enabled;
        InitDirectDraw();
        if (format != CDSRasterBlit::InvalidFormat) {
            IDSImage::Point size(Width(), Height());
            ResizeClientAndDisplayMode(size.x, size.y, format, true, true);
        }
    }
}

void CDSApp::QueueMouseEvent(ushort category, ushort buttons, LPARAM coordinates) {
    if (!appActive)
        return;
    int x = GET_X_LPARAM(coordinates);
    int y = GET_Y_LPARAM(coordinates);
    if (windowed) {
        x = x * Width() / displayBounds.Width();
        y = y * Height() / displayBounds.Height();
    }
    CDSEventRecord event;
    queuedMousePosition.Set(x, y);
    memcpy(event.mouse, queuedMousePosition.coordinates, sizeof(event.mouse));
    event.category = category;
    event.buttons = buttons;
    PostEvent(&event);
}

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
        if (appActive)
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
