#include "CDSMemQueue.h"
#include "GameText.h"
#include "CDSClassRegistry.h"
#include "CDSCriticalSection.h"
#include "CDSSimpleException.h"
#include <string.h>

void CDSMemQueue::Init(int increment) {
    capacity = 0;
    readIndex = 0;
    writeIndex = 0;
    used = 0;
    criticalSection = 0;
    growth = increment;
}

void CDSMemQueue::Lock() {
    if (criticalSection)
        criticalSection->Enter();
}

void CDSMemQueue::Unlock() {
    if (criticalSection)
        criticalSection->Leave();
}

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

void CDSMemQueue::Reset() {
    Lock();
    writeIndex = 0;
    readIndex = 0;
    used = 0;
    Unlock();
}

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

void CDSMemQueue::Configure(int initialSize, int increment, bool synchronized) {
    Init(increment);
    buffer.clear();
    if (initialSize)
        buffer.allocate(initialSize);
    capacity = initialSize;
    if (synchronized)
        criticalSection = new CDSCriticalSection;
}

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

CDSMemQueue::CDSMemQueue() {
    Init(DefaultGrowth);
}

ClassRegEntry* CDSMemQueue::GetObjectClassTable() {
    return &memoryQueueClass;
}

CDSMemQueue::~CDSMemQueue() {
    delete criticalSection;
}

void* __cdecl CDSMemQueue::CreateObject() {
    return new CDSMemQueue;
}

ClassRegEntry memoryQueueClass(CDSMemQueue::ClassId, &objectClass, CDSMemQueue::CreateObject);
