#pragma once

#include "IDSVideoSource.h"
#include "IDSStream.h"
#include "IDSAudioSource.h"
#include "CDSMemQueue.h"
#include "CDynPtrArray.h"
#include "CDSClassRegistry.h"

class CDSDsmFile : public CDSObject, public IDSVideoSource,
                   public IDSAudioSource, public IDSReferenced,
                   public IDSStreamable, public IDSResource {
    static CDSInterfaceLink videoSourceLink;
    static CDSInterfaceLink audioSourceLink;
    static CDSInterfaceLink referencedLink;
    static CDSInterfaceLink streamableLink;
    static CDSInterfaceLink resourceLink;

    enum { Audio = 1, Video = 2 };
    enum {
        VideoHeaderSize = sizeof(IDSImage::Point) + sizeof(CDSRasterBlit::Format) + 2 * sizeof(uint),
        HeaderSize = sizeof(uint) + VideoHeaderSize + sizeof(IDSAudioSource::Format),
        InitialQueueSize = 1024 * 1024,
        QueueGrowth = 512 * 1024
    };
    STATIC_ASSERT(HeaderSize == 36);

    struct Cursor {
        uchar users;
        uint offset;
        uint audioRemaining;
        CDSMemQueue videoFrames;
        volatile int pendingFrames;
    };
    STATIC_ASSERT(sizeof(Cursor) == 0x30);

    CDSStreamRef source;
    longlong streamStart;
    uint streamSize;
    CDynPtrArray cursors;
public:
    enum { ClassId = 0x4c };
    static ClassRegEntry classInfo;

    virtual CDSObject* GetOwner() { return this; }
    virtual void CloseStream() {}
    virtual void Preload() {}
    virtual void Serialize(IDSStream*) {}
    virtual void ResetCursor(CursorHandle&, IDSImage*) {}
    virtual void Read(Handle& handle, void* buffer, uint size);
    virtual void DecodeFrame(CursorHandle& handle, IDSImage* image);
    CDSDsmFile();
    virtual ClassRegEntry* GetObjectClassTable();
    virtual void ReleaseObject();
    virtual ~CDSDsmFile();
    virtual void Deserialize(IDSStream* stream);
    void ReleaseHandle(Cursor* cursor, uchar user);
    static void* CreateObject();
    virtual void Close(Handle handle);
    virtual void ReleaseCursor(CursorHandle cursor);
    Cursor* AcquireHandle(uchar user);
    virtual Handle Open();
    virtual CursorHandle CreateCursor();
    virtual IDSImage* CreateBoundClone();
};

STATIC_ASSERT(sizeof(CDSDsmFile) == 0x68);
