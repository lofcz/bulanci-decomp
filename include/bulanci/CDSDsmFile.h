#pragma once

#include "CDSFlxFile.h"
#include "IDSAudioSource.h"
#include "CDSMemQueue.h"
#include "CDynPtrArray.h"
#include "CDSClassRegistry.h"

extern ClassRegEntry dsmClass;

class CDSDsmFile : public CDSObject, public IDSVideoSource,
                   public IDSAudioSource, public IDSReferenced,
                   public IDSStreamable, public IDSResource {
    enum { Audio = 1, Video = 2 };
    enum {
        VideoHeaderSize = sizeof(IDSImage::Point) + sizeof(int) + 2 * sizeof(uint),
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

    virtual CDSObject* GetOwner() { return this; }
    virtual void CloseStream() {}
    virtual void GetSourceInfo() {}
    virtual void Serialize(IDSStream*) {}
    virtual void ResetCursor(uint*, IDSImage*) {}
    virtual void Read(void** handle, void* buffer, uint size);
    virtual void DecodeFrame(uint* handle, IDSImage* image);
    CDSDsmFile();
    virtual ClassRegEntry* GetObjectClassTable();
    virtual void ReleaseObject();
    virtual ~CDSDsmFile();
    virtual void Deserialize(IDSStream* stream);
    void ReleaseHandle(Cursor* cursor, uchar user);
    static void* CreateObject();
    virtual void Close(void* handle);
    virtual void ReleaseCursor(uint cursor);
    Cursor* AcquireHandle(uchar user);
    virtual void* Open();
    virtual uint CreateCursor();
    virtual IDSImage* CreateBoundClone();
};

STATIC_ASSERT(sizeof(CDSDsmFile) == 0x68);
