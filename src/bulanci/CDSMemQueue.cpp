#include "CDSMemQueue.h"
#include "GameText.h"

// !PROLOGUE BEGIN
#include "CDSClassRegistry.h"
#include "CDSCriticalSection.h"
#include "CDSSimpleException.h"
#include <string.h>
// !PROLOGUE END

// !FUNC 0x0043c1d0 BEGIN
void CDSMemQueue::Init(int increment) {
    capacity = 0;
    readIndex = 0;
    writeIndex = 0;
    used = 0;
    criticalSection = 0;
    growth = increment;
}
// !FUNC 0x0043c1d0 END

// !FUNC 0x0043c1f0 BEGIN
void CDSMemQueue::Lock() {
    if (criticalSection)
        EnterCriticalSection(criticalSection);
}
// !FUNC 0x0043c1f0 END

// !FUNC 0x0043c200 BEGIN
void CDSMemQueue::Unlock() {
    if (criticalSection)
        LeaveCriticalSection(criticalSection);
}
// !FUNC 0x0043c200 END

// !FUNC 0x0043c210 BEGIN
void CDSMemQueue::Read(void* destination, int length) {
    Lock();
    try {
        if (used < length)
            CDSSimpleException::CDSSimpleException_Throw(
                CDSSimpleException::QueueUnderflow, GameText::QueueUnderflow);
        uchar* output = static_cast<uchar*>(destination);
        while (length) {
            int contiguous = capacity - readIndex;
            int chunk = contiguous > length ? length : contiguous;
            if (chunk) {
                memcpy(output, buffer.get() + readIndex, chunk);
                output += chunk;
                readIndex += chunk;
                length -= chunk;
                used -= chunk;
            }
            if (readIndex == capacity)
                readIndex = 0;
        }
    } catch (CDSException*) {
        Unlock();
        throw;
    }
    Unlock();
}
// !FUNC 0x0043c210 END

// !FUNC 0x0043c2e0 BEGIN
void CDSMemQueue::Skip(int length) {
    Lock();
    try {
        if (used < length)
            CDSSimpleException::CDSSimpleException_Throw(
                CDSSimpleException::QueueUnderflow, GameText::QueueUnderflow);
        readIndex += length;
        used -= length;
        if (readIndex >= capacity)
            readIndex -= capacity;
    } catch (CDSException*) {
        Unlock();
        throw;
    }
    Unlock();
}
// !FUNC 0x0043c2e0 END

// !FUNC 0x0043c380 BEGIN
void CDSMemQueue::Reset() {
    Lock();
    writeIndex = 0;
    readIndex = 0;
    used = 0;
    Unlock();
}
// !FUNC 0x0043c380 END

// !FUNC 0x0043c450 BEGIN
void CDSMemQueue::Resize(int minimum) {
    if (minimum <= capacity)
        return;
    if (!growth)
        CDSSimpleException::CDSSimpleException_Throw(
            CDSSimpleException::QueueOverflow, GameText::QueueOverflow);
    int nextCapacity = (minimum + growth - 1) / growth * growth;
    if (used && writeIndex <= readIndex) {
        CDSHeapBuffer replacement(nextCapacity);
        int nextRead = readIndex + (nextCapacity - capacity);
        if (writeIndex)
            memcpy(replacement.get(), buffer.get(), writeIndex);
        memcpy(&replacement[nextRead], &buffer[readIndex], capacity - readIndex);
        buffer.take(replacement);
        readIndex = nextRead;
        capacity = nextCapacity;
    } else {
        buffer.resize(nextCapacity);
        capacity = nextCapacity;
    }
}
// !FUNC 0x0043c450 END

// !FUNC 0x0043c590 BEGIN
void CDSMemQueue::Configure(int initialSize, int increment, bool synchronized) {
    Init(increment);
    buffer.clear();
    if (initialSize)
        buffer.allocate(initialSize);
    capacity = initialSize;
    if (synchronized)
        criticalSection = new CDSCriticalSection;
}
// !FUNC 0x0043c590 END

// !FUNC 0x0043c620 BEGIN
void CDSMemQueue::Write(const void* data, int length) {
    Lock();
    try {
        Resize(used + length);
        const uchar* source = static_cast<const uchar*>(data);
        while (length) {
            int contiguous = capacity - writeIndex;
            int chunk = contiguous > length ? length : contiguous;
            if (chunk) {
                memcpy(buffer.get() + writeIndex, source, chunk);
                source += chunk;
                writeIndex += chunk;
                used += chunk;
                length -= chunk;
            }
            if (writeIndex == capacity)
                writeIndex = 0;
        }
    } catch (CDSException*) {
        Unlock();
        throw;
    }
    Unlock();
}
// !FUNC 0x0043c620 END

// !FUNC 0x0043c6f0 BEGIN
void CDSMemQueue::AppendStream(IDSStream* stream, int length) {
    Lock();
    try {
        Resize(used + length);
        while (length) {
            int contiguous = capacity - writeIndex;
            int chunk = contiguous > length ? length : contiguous;
            if (chunk) {
                stream->ReadBytes(&buffer[writeIndex], chunk);
                writeIndex += chunk;
                used += chunk;
                length -= chunk;
            }
            if (writeIndex == capacity)
                writeIndex = 0;
        }
    } catch (CDSException*) {
        Unlock();
        throw;
    }
    Unlock();
}
// !FUNC 0x0043c6f0 END

// !FUNC 0x0043c3a0 BEGIN
CDSMemQueue::CDSMemQueue() {
    Init(DefaultGrowth);
}
// !FUNC 0x0043c3a0 END

// !FUNC 0x0043c3c0 BEGIN
ClassRegEntry* CDSMemQueue::GetObjectClassTable() {
    return &memoryQueueClass;
}
// !FUNC 0x0043c3c0 END

// !FUNC 0x0043c3d0 BEGIN
CDSMemQueue::~CDSMemQueue() {
    delete criticalSection;
}
// !FUNC 0x0043c3d0 END

// !FUNC 0x0043c550 BEGIN
void* __cdecl CDSMemQueue::CreateObject() {
    return new CDSMemQueue;
}
// !FUNC 0x0043c550 END

// !FUNC 0x0043c570 BEGIN
// !FUNC 0x0043c570 END

// !FUNC 0x0047db30 BEGIN
ClassRegEntry memoryQueueClass(CDSMemQueue::ClassId, &objectClass, CDSMemQueue::CreateObject);
// !FUNC 0x0047db30 END

// !FUNC 0x0047ed90 BEGIN
// !FUNC 0x0047ed90 END
