#pragma once

#include "IDSVideoSource.h"
#include "CDSHeapBuffer.h"
#include "IDSStream.h"

class CDSFlxFile
    : public CDSObject,
      public IDSVideoSource,
      public IDSReferenced,
      public IDSStreamable,
      public IDSResource {
    static CDSInterfaceLink videoSourceLink;
    static CDSInterfaceLink referencedLink;
    static CDSInterfaceLink streamableLink;
    static CDSInterfaceLink resourceLink;

    LONGLONG frameDataStart;
    CDSStreamRef stream;
    CDSHeapBuffer frameData;
    uint loopOffset, frameDataSize, maxFrameSize;
    int colorKey;

public:
    enum { ClassId = 0x34 };
    static ClassRegEntry classInfo;

    virtual CDSObject* GetOwner();
    virtual CursorHandle CreateCursor() { return 0; }
    virtual void ReleaseCursor(CursorHandle) {}
    virtual void Serialize(IDSStream*) {}

    virtual void Deserialize(IDSStream* source);
    virtual void CloseStream();
    static void DecodeRleColor(size_t bytes, const uchar* source, void* destination);
    static void DecodeDeltaColor(size_t bytes, const uchar* source, void* destination);
    static void DecodeCopyColor(size_t bytes, void* source, void* destination);
    static void DecodePaletteRgb(size_t bytes, const uchar* source, void* destination);
    virtual void ResetCursor(CursorHandle& cursor, IDSImage* image);
    static void DecodeRegionList(size_t bytes, const uchar* source, CDSImage::Raster* image);
    virtual ClassRegEntry* GetObjectClassTable();
    virtual void ReleaseObject();
    static void* CreateObject();
    virtual IDSImage* CreateBoundClone();
    virtual void DecodeFrame(CursorHandle& cursor, IDSImage* image);
};

C_ASSERT(sizeof(CDSFlxFile) == 0x50);
