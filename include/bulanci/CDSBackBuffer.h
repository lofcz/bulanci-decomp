#ifndef BULANCI_CDSBACKBUFFER_H
#define BULANCI_CDSBACKBUFFER_H

#include <globals.h>
#include <Guiddef.h>
#include "CDSObject.h"
#include "CDSImage.h"

struct DrawColorKey {
    DWORD low, high;
};

struct DrawSurfaceDesc {
    DWORD size;
    DWORD flags;
    DWORD height;
    DWORD width;
    union {
        long pitch;
        DWORD linearSize;
    };
    DWORD backBufferCount;
    union {
        DWORD mipMapCount;
        DWORD zBufferBitDepth;
        DWORD refreshRate;
    };
    DWORD alphaBitDepth;
    DWORD reserved;
    uchar* pixels;
    DrawColorKey destOverlayKey, destBlitKey, sourceOverlayKey, sourceBlitKey;
    DWORD pixelFormatSize;
    DWORD pixelFormatFlags;
    DWORD fourCC;
    DWORD bitCount;
    DWORD redMask, greenMask, blueMask, alphaMask;
    DWORD caps;
};
STATIC_ASSERT(sizeof(DrawSurfaceDesc) == 0x6c);

struct DrawClipper;
struct IDirectDraw;
struct IDirectDrawPalette;
struct _DDBLTFX;
struct _DDBLTBATCH;
struct _DDOVERLAYFX;
struct _DDSCAPS;
struct _DDPIXELFORMAT;

struct DirectDrawObject {
    virtual HRESULT __stdcall QueryInterface(const GUID& iid, void** object) = 0;
    virtual ulong __stdcall AddRef() = 0;
    virtual ulong __stdcall Release() = 0;
};

struct DrawSurface : DirectDrawObject {
    typedef HRESULT (__stdcall *EnumCallback)(DrawSurface*, DrawSurfaceDesc*, void*);

    virtual HRESULT __stdcall AddAttachedSurface(DrawSurface*) = 0;
    virtual HRESULT __stdcall AddOverlayDirtyRect(RECT*) = 0;
    virtual HRESULT __stdcall Blt(RECT* destination, DrawSurface* source, RECT* sourceRect,
                                  DWORD flags, _DDBLTFX* effects) = 0;
    virtual HRESULT __stdcall BltBatch(_DDBLTBATCH*, DWORD, DWORD) = 0;
    virtual HRESULT __stdcall BltFast(DWORD, DWORD, DrawSurface*, RECT*, DWORD) = 0;
    virtual HRESULT __stdcall DeleteAttachedSurface(DWORD, DrawSurface*) = 0;
    virtual HRESULT __stdcall EnumAttachedSurfaces(void*, EnumCallback) = 0;
    virtual HRESULT __stdcall EnumOverlayZOrders(DWORD, void*, EnumCallback) = 0;
    virtual HRESULT __stdcall Flip(DrawSurface*, DWORD) = 0;
    virtual HRESULT __stdcall GetAttachedSurface(_DDSCAPS*, DrawSurface**) = 0;
    virtual HRESULT __stdcall GetBltStatus(DWORD) = 0;
    virtual HRESULT __stdcall GetCaps(_DDSCAPS*) = 0;
    virtual HRESULT __stdcall GetClipper(DrawClipper**) = 0;
    virtual HRESULT __stdcall GetColorKey(DWORD, DrawColorKey*) = 0;
    virtual HRESULT __stdcall GetDC(HANDLE*) = 0;
    virtual HRESULT __stdcall GetFlipStatus(DWORD) = 0;
    virtual HRESULT __stdcall GetOverlayPosition(long*, long*) = 0;
    virtual HRESULT __stdcall GetPalette(IDirectDrawPalette**) = 0;
    virtual HRESULT __stdcall GetPixelFormat(_DDPIXELFORMAT*) = 0;
    virtual HRESULT __stdcall GetSurfaceDesc(DrawSurfaceDesc*) = 0;
    virtual HRESULT __stdcall Initialize(IDirectDraw*, DrawSurfaceDesc*) = 0;
    virtual HRESULT __stdcall IsLost() = 0;
    virtual HRESULT __stdcall Lock(RECT* area, DrawSurfaceDesc* desc, DWORD flags, HANDLE event) = 0;
    virtual HRESULT __stdcall ReleaseDC(HANDLE) = 0;
    virtual HRESULT __stdcall Restore() = 0;
    virtual HRESULT __stdcall SetClipper(DrawClipper*) = 0;
    virtual HRESULT __stdcall SetColorKey(DWORD, DrawColorKey*) = 0;
    virtual HRESULT __stdcall SetOverlayPosition(long, long) = 0;
    virtual HRESULT __stdcall SetPalette(IDirectDrawPalette*) = 0;
    virtual HRESULT __stdcall Unlock(void* pixels) = 0;
    virtual HRESULT __stdcall UpdateOverlay(RECT*, DrawSurface*, RECT*, DWORD, _DDOVERLAYFX*) = 0;
    virtual HRESULT __stdcall UpdateOverlayDisplay(DWORD) = 0;
    virtual HRESULT __stdcall UpdateOverlayZOrder(DWORD, DrawSurface*) = 0;
};

class CDSBackBuffer : public CDSObject, public IDSImage {
    DrawSurface* surface;

public:
    enum { ClassId = 0x19 };

    // !DECL 0x0042af80 BEGIN
    static void* CreateObject();
    // !DECL 0x0042af80 END
    CDSBackBuffer() : surface(0) {}
    DrawSurface* GetSurface() const { return surface; }
    virtual CDSObject* GetOwner() { return this; }
    virtual void ReleaseObject() { delete this; }
    // !DECL 0x004298b0 BEGIN
    uchar RestoreSurface();
    // !DECL 0x004298b0 END
    // !DECL 0x004298d0 BEGIN
    uchar LockSurface();
    // !DECL 0x004298d0 END
    // !DECL 0x00429930 BEGIN
    uchar UnlockSurface();
    // !DECL 0x00429930 END
    // !DECL 0x00429960 BEGIN
    void ReleaseSurface();
    // !DECL 0x00429960 END
    // !DECL 0x0042a1c0 BEGIN
    void RebuildSurface();
    // !DECL 0x0042a1c0 END
    // !DECL 0x0042ad20 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x0042ad20 END
    // !DECL 0x0042ad30 BEGIN
    // !DECL 0x0042ad30 END
    // !DECL 0x0042adb0 BEGIN
    // !DECL 0x0042adb0 END

    // !DECL 0x0042ad40 BEGIN
    virtual ~CDSBackBuffer();
    // !DECL 0x0042ad40 END
};
STATIC_ASSERT(sizeof(CDSBackBuffer) == 0x50);

#endif
