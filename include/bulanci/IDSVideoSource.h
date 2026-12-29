#pragma once

#include "CDSImage.h"

class __declspec(novtable) IDSVideoSource : public IDSInterface {
public:
    enum { InterfaceId = 14 };
    static CDSClassRegistry interfaceInfo;
    typedef UINT_PTR CursorHandle;

    struct Format {
        IDSImage::Point dimensions;
        CDSRasterBlit::Format pixelFormat;
        uint durationMs;
        uint frameCount;

        bool NeedsNewFrame(const Format& other) const {
            return dimensions != other.dimensions || pixelFormat != other.pixelFormat;
        }
    };

    Format format;

    uint FrameTime(uint index) const { return index * format.durationMs / format.frameCount; }

    virtual CDSClassRegistry* GetInterfaceTypeInfo();
    virtual void CloseStream() = 0;
    virtual CursorHandle CreateCursor() = 0;
    virtual void ResetCursor(CursorHandle& cursor, IDSImage* image) = 0;
    virtual void DecodeFrame(CursorHandle& cursor, IDSImage* image) = 0;
    virtual void ReleaseCursor(CursorHandle cursor) = 0;
    virtual IDSImage* CreateBoundClone() = 0;
};

C_ASSERT(sizeof(IDSVideoSource::CursorHandle) == 4);
C_ASSERT(sizeof(IDSVideoSource::Format) == 20);
C_ASSERT(sizeof(IDSVideoSource) == 0x18);
