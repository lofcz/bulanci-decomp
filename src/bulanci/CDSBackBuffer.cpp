#include "CDSBackBuffer.h"
#include "CDSClassRegistry.h"
#include "CDSApp.h"
#include "CDSDirectXException.h"
#include <string.h>

// !FUNC 0x0047c5a0 BEGIN
ClassRegEntry backBufferClass(CDSBackBuffer::ClassId, &objectClass, CDSBackBuffer::CreateObject);
// !FUNC 0x0047c5a0 END

// !FUNC 0x0047e5a0 BEGIN
// !FUNC 0x0047e5a0 END

// !FUNC 0x0047c5d0 BEGIN
CDSInterfaceLink backBufferImage(&backBufferClass, &imageInterfaceType,
    CastClassInterface<CDSBackBuffer, IDSImage>);
// !FUNC 0x0047c5d0 END

// !FUNC 0x0047e5b0 BEGIN
// !FUNC 0x0047e5b0 END

// !FUNC 0x0042af80 BEGIN
void* CDSBackBuffer::CreateObject() {
    return new CDSBackBuffer;
}
// !FUNC 0x0042af80 END

// !FUNC 0x004298b0 BEGIN
uchar CDSBackBuffer::RestoreSurface() {
    return SUCCEEDED(surface->Restore());
}
// !FUNC 0x004298b0 END

// !FUNC 0x004298d0 BEGIN
uchar CDSBackBuffer::LockSurface() {
    DrawSurfaceDesc desc;
    memset(&desc, 0, sizeof(desc));
    desc.size = sizeof(desc);
    if (FAILED(surface->Lock(NULL, &desc, DDLOCK_WAIT, NULL)))
        return false;
    BindFromSurfaceDesc(desc);
    return true;
}
// !FUNC 0x004298d0 END

// !FUNC 0x00429930 BEGIN
uchar CDSBackBuffer::UnlockSurface() {
    ClearBufferPointers();
    return SUCCEEDED(surface->Unlock(NULL));
}
// !FUNC 0x00429930 END

// !FUNC 0x00429960 BEGIN
void CDSBackBuffer::ReleaseSurface() {
    if (pixels.get())
        UnlockSurface();
    if (surface) {
        surface->Release();
        surface = 0;
    }
    FreeBuffers();
}
// !FUNC 0x00429960 END

// !FUNC 0x0042a1c0 BEGIN
void CDSBackBuffer::RebuildSurface() {
    ReleaseSurface();
    CDSApp* app = dsApp;
    CDSRect::Size size = app->GetBounds().GetSize();
    surface = app->CreateSurface(size.width, size.height, DDSCAPS_BACKBUFFER);
    if (!LockSurface())
        CDSDirectXException::CDSDirectXException_ThrowFromHresult(CDSDirectXException::DirectDraw, E_FAIL);
    UnlockSurface();
}
// !FUNC 0x0042a1c0 END

// !FUNC 0x0042ad20 BEGIN
ClassRegEntry* CDSBackBuffer::GetObjectClassTable() {
    return &backBufferClass;
}
// !FUNC 0x0042ad20 END

// !FUNC 0x0042ad30 BEGIN
// !FUNC 0x0042ad30 END

// !FUNC 0x0042adb0 BEGIN
// !FUNC 0x0042adb0 END

// !FUNC 0x0042ad40 BEGIN
CDSBackBuffer::~CDSBackBuffer() {
    ReleaseSurface();
}
// !FUNC 0x0042ad40 END

