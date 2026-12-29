#include "CDSBackBuffer.h"
#include "CDSClassRegistry.h"
#include "CDSApp.h"
#include "CDSDirectXException.h"
#include <string.h>

ClassRegEntry backBufferClass(CDSBackBuffer::ClassId, &objectClass, CDSBackBuffer::CreateObject);

CDSInterfaceLink backBufferImage(&backBufferClass, &imageInterfaceType,
    CastClassInterface<CDSBackBuffer, IDSImage>);

void* CDSBackBuffer::CreateObject() {
    return new CDSBackBuffer;
}

uchar CDSBackBuffer::RestoreSurface() {
    return SUCCEEDED(surface->Restore());
}

uchar CDSBackBuffer::LockSurface() {
    DDSURFACEDESC desc;
    memset(&desc, 0, sizeof(desc));
    desc.dwSize = sizeof(desc);
    if (FAILED(surface->Lock(NULL, &desc, DDLOCK_WAIT, NULL)))
        return false;
    BindFromSurfaceDesc(desc);
    return true;
}

uchar CDSBackBuffer::UnlockSurface() {
    ClearBufferPointers();
    return SUCCEEDED(surface->Unlock(NULL));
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
        CDSDirectXException::CDSDirectXException_ThrowFromHresult(CDSDirectXException::DirectDraw, E_FAIL);
    UnlockSurface();
}

ClassRegEntry* CDSBackBuffer::GetObjectClassTable() {
    return &backBufferClass;
}

CDSBackBuffer::~CDSBackBuffer() {
    ReleaseSurface();
}
