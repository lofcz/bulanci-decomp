#ifndef BULANCI_CDS_DSM_FILE_H
#define BULANCI_CDS_DSM_FILE_H

#include "CDSFlxFile.h"
#include "CDSWav.h"
#include "CDSMemQueue.h"
#include "CDynPtrArray.h"
#include "CDSClassRegistry.h"

extern ClassRegEntry dsmClass;

class CDSDsmFile : public CDSObject::VirtualBase, public IDSVideoSource,
                   public IDSAudioSource, public IDSReferenced,
                   public IDSStreamable, public IDSResource {
    enum { Audio = 1, Video = 2, HeaderSize = 36 };

    // Audio and video cursors share a demultiplexer and its queued JPEG frames.
    struct Cursor {
        uchar users;
        uint offset;
        uint audioRemaining;
        CDSMemQueue queue;
        // Q14: Read publishes frames after unlocking at 428BEE. DecodeFrame
        // polls at 428C73 and consumes one before taking the queue lock.
        volatile int pendingFrames;
    };
    STATIC_ASSERT(sizeof(Cursor) == 0x30);

    CDSStreamRef source;
    longlong start;
    uint streamSize;
    CDynPtrArray cursors;

    void SetSource(IDSStream* stream);

public:
    virtual CDSObject* GetOwner() { return reinterpret_cast<CDSObject*>(this); }
    virtual void CloseStream() {}
    virtual void GetSourceInfo() {}
    virtual void Serialize(IDSStream*) {}
    virtual void ResetCursor(uint*, IDSImage*) {}
    // !DECL 0x00428ad0 BEGIN
    /* 428AD0 */ virtual void Read(void** handle, void* buffer, uint size);
    // !DECL 0x00428ad0 END
    // !DECL 0x00428c40 BEGIN
    /* 428C40 */ virtual void DecodeFrame(uint* cursor, IDSImage* image);
    // !DECL 0x00428c40 END
    // !DECL 0x00428d40 BEGIN
    /* 428D40 */ CDSDsmFile();
    // !DECL 0x00428d40 END
    // !DECL 0x00428db0 BEGIN
    /* 428DB0 */ virtual char** GetObjectClassTable();
    // !DECL 0x00428db0 END
    // !DECL 0x00428e40 BEGIN
    /* 428E40 */ virtual void ReleaseObject();
    // !DECL 0x00428e40 END
    // !DECL 0x00428ec0 BEGIN
    /* 428EC0 */ virtual ~CDSDsmFile();
    // !DECL 0x00428ec0 END
    // !DECL 0x00428f80 BEGIN
    /* 428F80 */ virtual void Deserialize(IDSStream* stream);
    // !DECL 0x00428f80 END
    // !DECL 0x00428ff0 BEGIN
    /* 428FF0 */ void ReleaseHandle(Cursor* cursor, uchar user);
    // !DECL 0x00428ff0 END
    // !DECL 0x00429040 BEGIN
    /* 429040 */ static void* CreateObject();
    // !DECL 0x00429040 END
    // !DECL 0x00429080 BEGIN
    /* 429080 */ virtual void Close(void* handle);
    // !DECL 0x00429080 END
    // !DECL 0x004290a0 BEGIN
    /* 4290A0 */ virtual void ReleaseCursor(uint cursor);
    // !DECL 0x004290a0 END
    // !DECL 0x004290c0 BEGIN
    /* 4290C0 */ Cursor* AcquireHandle(uchar user);
    // !DECL 0x004290c0 END
    // !DECL 0x00429190 BEGIN
    /* 429190 */ virtual void* Open();
    // !DECL 0x00429190 END
    // !DECL 0x004291b0 BEGIN
    /* 4291B0 */ virtual uint CreateCursor();
    // !DECL 0x004291b0 END
    // !DECL 0x00439ac0 BEGIN
    /* 439AC0 */ virtual IDSImage* CreateBoundClone();
    // !DECL 0x00439ac0 END
};

STATIC_ASSERT(sizeof(CDSDsmFile) == 0x68);

#endif
