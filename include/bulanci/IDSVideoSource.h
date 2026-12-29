#pragma once

#include "CDSImage.h"

class __declspec(novtable) IDSVideoSource : public IDSInterface {
public:
    enum { InterfaceId = 14 };
    static CDSClassRegistry interfaceInfo;
    typedef UINT_PTR CursorHandle;

    IDSImage::Point dimensions;
    CDSRasterBlit::Format format;
    uint durationMs, frameCount;

    void SetTiming(uint milliseconds, uint count) {
        durationMs = milliseconds;
        frameCount = count;
    }

    uint FrameTime(uint index) const { return index * durationMs / frameCount; }

    virtual CDSClassRegistry* GetInterfaceTypeInfo();
    virtual void CloseStream() = 0;
    virtual CursorHandle CreateCursor() = 0;
    virtual void ResetCursor(CursorHandle& cursor, IDSImage* image) = 0;
    virtual void DecodeFrame(CursorHandle& cursor, IDSImage* image) = 0;
    virtual void ReleaseCursor(CursorHandle cursor) = 0;
    virtual IDSImage* CreateBoundClone() = 0;
};

STATIC_ASSERT(sizeof(IDSVideoSource::CursorHandle) == 4);
STATIC_ASSERT(sizeof(IDSVideoSource) == 0x18);
