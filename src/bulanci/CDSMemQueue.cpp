#include "CDSMemQueue.h"

// !PROLOGUE BEGIN
#include "CDSSimpleException.h"
#include "_Globals.h"
#include <string.h>

static inline void ReleaseBuffer(uchar*& block) {
    if (block)
        reinterpret_cast<_Globals*>(&DAT_004b7c94)->Runtime_Free(block);
    block = 0;
}

static inline void AllocateBuffer(uchar*& block, size_t size) {
    ReleaseBuffer(block);
    _Globals* allocator = reinterpret_cast<_Globals*>(&DAT_004b7c94);
    block = static_cast<uchar*>(allocator->Runtime_MallocOrThrow(size));
}

inline CDSMemQueue::Allocation::Allocation(int size) : data(0) {
    AllocateBuffer(data, size);
}

inline CDSMemQueue::Allocation::~Allocation() {
    if (data)
        reinterpret_cast<_Globals*>(&DAT_004b7c94)->Runtime_Free(data);
}

extern "C" {
    __declspec(dllimport) void __stdcall InitializeCriticalSection(CRITICAL_SECTION* section);
    __declspec(dllimport) void __stdcall EnterCriticalSection(CRITICAL_SECTION* section);
    __declspec(dllimport) void __stdcall LeaveCriticalSection(CRITICAL_SECTION* section);
    __declspec(dllimport) void __stdcall DeleteCriticalSection(CRITICAL_SECTION* section);
}

struct QueueCriticalSection : public CRITICAL_SECTION {
    QueueCriticalSection() { InitializeCriticalSection(this); }
    ~QueueCriticalSection() { DeleteCriticalSection(this); }
};
// !PROLOGUE END

// !FUNC 0x0043c1d0 BEGIN
/* 43C1D0-43C1EB 0001B */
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
/* 43C1F0-43C1FF 0000F */
void CDSMemQueue::Lock() {
    if (criticalSection)
        EnterCriticalSection(criticalSection);
}
// !FUNC 0x0043c1f0 END

// !FUNC 0x0043c200 BEGIN
/* 43C200-43C20F 0000F */
void CDSMemQueue::Unlock() {
    if (criticalSection)
        LeaveCriticalSection(criticalSection);
}
// !FUNC 0x0043c200 END

// !FUNC 0x0043c210 BEGIN
/* 43C210-43C2D7 000C7 */
void CDSMemQueue::Read(void* destination, int length) {
    Lock();
    try {
        if (used < length)
            CDSSimpleException::CDSSimpleException_Throw(0x15, 0x18);
        uchar* out = static_cast<uchar*>(destination);
        while (length) {
            int remaining = capacity - readIndex;
            int chunk = remaining > length ? length : remaining;
            if (chunk) {
                memcpy(out, buffer.data + readIndex, chunk);
                out += chunk;
                readIndex += chunk;
                length -= chunk;
                used -= chunk;
            }
            if (readIndex == capacity)
                readIndex = 0;
        }
    } catch (...) {
        Unlock();
        throw;
    }
    Unlock();
}
// !FUNC 0x0043c210 END

// !FUNC 0x0043c2e0 BEGIN
/* 43C2E0-43C372 00092 */
void CDSMemQueue::Skip(int length) {
    Lock();
    try {
        if (used < length)
            CDSSimpleException::CDSSimpleException_Throw(0x15, 0x18);
        readIndex += length;
        used -= length;
        if (readIndex >= capacity)
            readIndex -= capacity;
    } catch (...) {
        Unlock();
        throw;
    }
    Unlock();
}
// !FUNC 0x0043c2e0 END

// !FUNC 0x0043c380 BEGIN
/* 43C380-43C39B 0001B */
void CDSMemQueue::Reset() {
    Lock();
    writeIndex = 0;
    readIndex = 0;
    used = 0;
    Unlock();
}
// !FUNC 0x0043c380 END

// !FUNC 0x0043c450 BEGIN
/* 43C450-43C54C 000FC */
void CDSMemQueue::Resize(int minimum) {
    if (minimum <= capacity)
        return;
    if (!growth)
        CDSSimpleException::CDSSimpleException_Throw(0x16, 0x19);
    int nextCapacity = (minimum + growth - 1) / growth * growth;
    _Globals* allocator = reinterpret_cast<_Globals*>(&DAT_004b7c94);
    if (used && writeIndex <= readIndex) {
        Allocation replacement(nextCapacity);
        int nextRead = readIndex - capacity + nextCapacity;
        if (writeIndex)
            memcpy(replacement.data, buffer.data, writeIndex);
        memcpy(replacement.data + nextRead, buffer.data + readIndex, capacity - readIndex);
        uchar* resized = replacement.Detach();
        if (buffer.data)
            allocator->Runtime_Free(buffer.data);
        buffer.data = resized;
        readIndex = nextRead;
    } else {
        buffer.data = static_cast<uchar*>(allocator->Runtime_ReallocOrThrow(buffer.data, nextCapacity));
    }
    capacity = nextCapacity;
}
// !FUNC 0x0043c450 END

// !FUNC 0x0043c590 BEGIN
/* 43C590-43C619 00089 */
void CDSMemQueue::Configure(int initialSize, int increment, bool synchronized) {
    Init(increment);
    ReleaseBuffer(buffer.data);
    if (initialSize)
        AllocateBuffer(buffer.data, initialSize);
    capacity = initialSize;
    if (synchronized)
        criticalSection = new QueueCriticalSection;
}
// !FUNC 0x0043c590 END

// !FUNC 0x0043c620 BEGIN
/* 43C620-43C6E4 000C4 */
void CDSMemQueue::Write(const void* data, int length) {
    Lock();
    try {
        Resize(used + length);
        const uchar* source = static_cast<const uchar*>(data);
        while (length) {
            int remaining = capacity - writeIndex;
            int chunk = remaining > length ? length : remaining;
            if (chunk) {
                memcpy(buffer.data + writeIndex, source, chunk);
                source += chunk;
                writeIndex += chunk;
                used += chunk;
                length -= chunk;
            }
            if (writeIndex == capacity)
                writeIndex = 0;
        }
    } catch (...) {
        Unlock();
        throw;
    }
    Unlock();
}
// !FUNC 0x0043c620 END

// !FUNC 0x0043c6f0 BEGIN
/* 43C6F0-43C7AC 000BC */
void CDSMemQueue::AppendStream(IDSStream* stream, int length) {
    Lock();
    try {
        Resize(used + length);
        while (length) {
            int remaining = capacity - writeIndex;
            int chunk = remaining > length ? length : remaining;
            if (chunk) {
                stream->ReadBytes(buffer.data + writeIndex, chunk);
                writeIndex += chunk;
                used += chunk;
                length -= chunk;
            }
            if (writeIndex == capacity)
                writeIndex = 0;
        }
    } catch (...) {
        Unlock();
        throw;
    }
    Unlock();
}
// !FUNC 0x0043c6f0 END

// !FUNC 0x0043c3a0 BEGIN
/* 43C3A0-43C3BA 0001A */
CDSMemQueue::CDSMemQueue() {
    Init(1024);
}
// !FUNC 0x0043c3a0 END

// !FUNC 0x0043c3c0 BEGIN
/* 43C3C0-43C3C6 00006 */
char** CDSMemQueue::GetObjectClassTable() {
    return reinterpret_cast<char**>(&DAT_004b84a8);
}
// !FUNC 0x0043c3c0 END

// !FUNC 0x0043c3d0 BEGIN
/* 43C3D0-43C44D 0007D */
CDSMemQueue::~CDSMemQueue() {
    delete criticalSection;
}
// !FUNC 0x0043c3d0 END

// !FUNC 0x0043c570 BEGIN
// Generated by VC8 for the virtual destructor.
// !FUNC 0x0043c570 END

