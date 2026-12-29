#ifndef BULANCI_CDS_QUEUE_STREAM_H
#define BULANCI_CDS_QUEUE_STREAM_H

#include "IDSStream.h"

class CDSMemQueue;

class CDSQueueStream : public CDSObject, public IDSStream, public IDSReferenced {
    CDSQueueStream() : queue(0) {}
    CDSMemQueue* queue;
    int origin;
    int length;
    int position;

    // !DECL 0x0043be90 BEGIN
    void DetachQueue();
    // !DECL 0x0043be90 END

public:
    enum { ClassId = 0x4b };

    // !DECL 0x0043c160 BEGIN
    static void* CreateObject();
    // !DECL 0x0043c160 END
    virtual CDSObject* GetOwner() { return this; }
    virtual void Flush() {}
    virtual void LockRegion(longlong, longlong) { RaiseUnsupportedOperation(LockError); }
    virtual void UnlockRegion(longlong, longlong) { RaiseUnsupportedOperation(UnlockError); }

    // !DECL 0x004289a0 BEGIN
    CDSQueueStream(CDSMemQueue* source, int size, int offset);
    // !DECL 0x004289a0 END
    // !DECL 0x0043bde0 BEGIN
    void AttachQueue(CDSMemQueue* source, int size, int offset);
    // !DECL 0x0043bde0 END
    // !DECL 0x0043be78 BEGIN
    // !DECL 0x0043be78 END
    // !DECL 0x00428960 BEGIN
    virtual void Close() {
        DetachQueue();
        flags = Closed;
    }
    // !DECL 0x00428960 END
    // !DECL 0x00428a20 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x00428a20 END
    // !DECL 0x00428a30 BEGIN
    // !DECL 0x00428a30 END
    // !DECL 0x00428a40 BEGIN
    // !DECL 0x00428a40 END
    // !DECL 0x00428a50 BEGIN
    virtual ~CDSQueueStream();
    // !DECL 0x00428a50 END
    // !DECL 0x00428ab0 BEGIN
    // !DECL 0x00428ab0 END
    // !DECL 0x00428d30 BEGIN
    // !DECL 0x00428d30 END
    // !DECL 0x00433c60 BEGIN
    virtual void ReleaseObject();
    // !DECL 0x00433c60 END
    // !DECL 0x00433d60 BEGIN
    // !DECL 0x00433d60 END
    // !DECL 0x0043beb0 BEGIN
    virtual longlong GetSize();
    // !DECL 0x0043beb0 END
    // !DECL 0x0043bee0 BEGIN
    virtual longlong TellPosition();
    // !DECL 0x0043bee0 END
    // !DECL 0x0043bf10 BEGIN
    virtual void SetSize(longlong size);
    // !DECL 0x0043bf10 END
    // !DECL 0x0043bf80 BEGIN
    virtual void Seek(longlong offset, int originMode);
    // !DECL 0x0043bf80 END
    // !DECL 0x0043c000 BEGIN
    virtual void ReadBytes(void* buffer, uint size);
    // !DECL 0x0043c000 END
    // !DECL 0x0043c0b0 BEGIN
    virtual void WriteBytes(const void* buffer, uint size);
    // !DECL 0x0043c0b0 END
    // !DECL 0x0043c1a0 BEGIN
    virtual CDsString GetStreamName();
    // !DECL 0x0043c1a0 END
};

STATIC_ASSERT(sizeof(CDSQueueStream) == 0x24);

#endif
