#pragma once

#include "IDSStream.h"

class CDSMemQueue;

class CDSQueueStream : public CDSObject, public IDSStream, public IDSReferenced {
    static CDSInterfaceLink streamLink;
    static CDSInterfaceLink referencedLink;

    CDSQueueStream() : queue(0) {}
    CDSMemQueue* queue;
    int origin;
    int length;
    int position;

    void DetachQueue();
public:
    enum { ClassId = 0x4b };
    static ClassRegEntry classInfo;

    static void* CreateObject();
    virtual CDSObject* GetOwner() { return this; }
    virtual void Flush() {}
    virtual void LockRegion(longlong, longlong) { RaiseUnsupportedOperation(LockError); }
    virtual void UnlockRegion(longlong, longlong) { RaiseUnsupportedOperation(UnlockError); }

    CDSQueueStream(CDSMemQueue* source, int size, int offset);
    void AttachQueue(CDSMemQueue* source, int size, int offset);
    virtual void Close() {
        DetachQueue();
        flags = Closed;
    }
    virtual ClassRegEntry* GetObjectClassTable();
    virtual ~CDSQueueStream();
    virtual void ReleaseObject();
    virtual longlong GetSize();
    virtual longlong TellPosition();
    virtual void SetSize(longlong size);
    virtual void Seek(longlong offset, int originMode);
    virtual void ReadBytes(void* buffer, uint size);
    virtual void WriteBytes(const void* buffer, uint size);
    virtual CDsString GetStreamName();
};

STATIC_ASSERT(sizeof(CDSQueueStream) == 0x24);
