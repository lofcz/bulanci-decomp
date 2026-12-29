#ifndef BULANCI_CDS_DSM_FILE_H
#define BULANCI_CDS_DSM_FILE_H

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
    // !DECL 0x00428ad0 BEGIN
    virtual void Read(void** handle, void* buffer, uint size);
    // !DECL 0x00428ad0 END
    // !DECL 0x00428c40 BEGIN
    virtual void DecodeFrame(uint* handle, IDSImage* image);
    // !DECL 0x00428c40 END
    // !DECL 0x00428d40 BEGIN
    CDSDsmFile();
    // !DECL 0x00428d40 END
    // !DECL 0x00428db0 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x00428db0 END
    // !DECL 0x00428e40 BEGIN
    virtual void ReleaseObject();
    // !DECL 0x00428e40 END
    // !DECL 0x00428ec0 BEGIN
    virtual ~CDSDsmFile();
    // !DECL 0x00428ec0 END
    // !DECL 0x00428f80 BEGIN
    virtual void Deserialize(IDSStream* stream);
    // !DECL 0x00428f80 END
    // !DECL 0x00428ff0 BEGIN
    void ReleaseHandle(Cursor* cursor, uchar user);
    // !DECL 0x00428ff0 END
    // !DECL 0x00429040 BEGIN
    static void* CreateObject();
    // !DECL 0x00429040 END
    // !DECL 0x00429080 BEGIN
    virtual void Close(void* handle);
    // !DECL 0x00429080 END
    // !DECL 0x004290a0 BEGIN
    virtual void ReleaseCursor(uint cursor);
    // !DECL 0x004290a0 END
    // !DECL 0x004290c0 BEGIN
    Cursor* AcquireHandle(uchar user);
    // !DECL 0x004290c0 END
    // !DECL 0x00429190 BEGIN
    virtual void* Open();
    // !DECL 0x00429190 END
    // !DECL 0x004291b0 BEGIN
    virtual uint CreateCursor();
    // !DECL 0x004291b0 END
    // !DECL 0x00439ac0 BEGIN
    virtual IDSImage* CreateBoundClone();
    // !DECL 0x00439ac0 END
};

STATIC_ASSERT(sizeof(CDSDsmFile) == 0x68);

#endif
