#ifndef BULANCI_IDS_STREAM_H
#define BULANCI_IDS_STREAM_H

#include "IDSInterface.h"

// The same stream slots are present on the memory, compression and filter
// streams at 0x4803dc, 0x480594 and 0x4870fc respectively.
class IDSStream : public IDSInterface {
public:
    enum { Closed = 0x20 };
    uint flags;

    virtual void ReadBytes(void* buffer, uint size) = 0;
    virtual void WriteBytes(const void* buffer, uint size) = 0;
    virtual void Flush() = 0;
    virtual longlong GetSize() = 0;
    virtual longlong TellPosition() = 0;
    virtual void SetSize(longlong size) = 0;
    virtual void Seek(longlong offset, int origin) = 0;
    virtual void LockRegion(longlong offset, longlong size) = 0;
    virtual void UnlockRegion(longlong offset, longlong size) = 0;
    virtual uint* GetStreamName(uint* result) = 0;
    virtual void Close() = 0;
};

STATIC_ASSERT(sizeof(IDSStream) == 8);

#endif
