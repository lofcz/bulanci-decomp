#include "CDSBackBuffer.h"
#include "CDSClassRegistry.h"
#include "CDSApp.h"
#include "CDSDirectXException.h"
#include <string.h>

DS_IMPLEMENT_CLASS(CDSBackBuffer, CDSObject);
DS_IMPLEMENT_INTERFACE(CDSBackBuffer, IDSImage, imageLink);

bool CDSBackBuffer::RestoreSurface() {
    if (FAILED(surface->Restore()))
        return false;
    return true;
}

bool CDSBackBuffer::LockSurface() {
    DDSURFACEDESC desc;
    memset(&desc, 0, sizeof(desc));
    desc.dwSize = sizeof(desc);
    if (FAILED(surface->Lock(NULL, &desc, DDLOCK_WAIT, NULL)))
        return false;
    BindFromSurfaceDesc(desc);
    return true;
}

bool CDSBackBuffer::UnlockSurface() {
    ClearBufferPointers();
    if (FAILED(surface->Unlock(NULL)))
        return false;
    return true;
}

void CDSBackBuffer::ReleaseSurface() {
    if (pixels.get())
        UnlockSurface();
    if (surface) {
        surface->Release();
        surface = 0;
    }
    FreeBuffers();
}

void CDSBackBuffer::RebuildSurface() {
    ReleaseSurface();
    CDSApp* app = dsApp;
    CDSRect::Size size = app->GetBounds().GetSize();
    surface = app->CreateSurface(size.width, size.height, DDSCAPS_BACKBUFFER);
    if (!LockSurface())
        CDSDirectXException::ThrowFromHResult(CDSDirectXException::DirectDraw, E_FAIL);
    UnlockSurface();
}

CDSBackBuffer::~CDSBackBuffer() {
    ReleaseSurface();
}
