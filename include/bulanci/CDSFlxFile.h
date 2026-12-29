#pragma once

#include "CDSImage.h"
#include "CDSHeapBuffer.h"
#include "IDSStream.h"

extern ClassRegEntry flxFileClass;

class __declspec(novtable) IDSVideoSource : public IDSInterface {
public:
    enum { InterfaceId = 14 };
    IDSImage::Point dimensions;
    int format;
    uint durationMs, frameCount;

    void SetTiming(uint milliseconds, uint count) {
        durationMs = milliseconds;
        frameCount = count;
    }

    uint FrameTime(uint index) const { return index * durationMs / frameCount; }

    virtual CDSClassRegistry* GetInterfaceTypeInfo();
    virtual void CloseStream() = 0;
    virtual uint CreateCursor() = 0;
    virtual void ResetCursor(uint* cursor, IDSImage* image) = 0;
    virtual void DecodeFrame(uint* cursor, IDSImage* image) = 0;
    virtual void ReleaseCursor(uint cursor) = 0;
    virtual IDSImage* CreateBoundClone() = 0;
};

STATIC_ASSERT(sizeof(IDSVideoSource) == 0x18);

class CDSFlxFile : public CDSObject, public IDSVideoSource, public IDSReferenced,
                   public IDSStreamable, public IDSResource {
    longlong frameDataStart;
    CDSStreamRef stream;
    CDSHeapBuffer frameData;
    uint loopOffset, frameDataSize, maxFrameSize;
    int colorKey;
public:
    enum { ClassId = 0x34 };

    virtual CDSObject* GetOwner();
    virtual uint CreateCursor() { return 0; }
    virtual void ReleaseCursor(uint) {}
    virtual void Serialize(IDSStream*) {}

    virtual void Deserialize(IDSStream* source);
    virtual void CloseStream();
    static void DecodeRleColor(size_t bytes, const uchar* source, void* destination);
    static void DecodeDeltaColor(size_t bytes, const uchar* source, void* destination);
    static void DecodeCopyColor(size_t bytes, void* source, void* destination);
    static void DecodePaletteRgb(size_t bytes, const uchar* source, void* destination);
    virtual void ResetCursor(uint* cursor, IDSImage* image);
    static void DecodeRegionList(size_t bytes, const uchar* source, CDSImage::Raster* image);
    virtual ClassRegEntry* GetObjectClassTable();
    virtual void ReleaseObject();
    static void* CreateObject();
    virtual IDSImage* CreateBoundClone();
    virtual void DecodeFrame(uint* cursor, IDSImage* image);
};

STATIC_ASSERT(sizeof(CDSFlxFile) == 0x50);
