#ifndef BULANCI_CDS_HEAP_BUFFER_H
#define BULANCI_CDS_HEAP_BUFFER_H

#include "CDSAllocator.h"

class CDSHeapBuffer {
    friend class IDSImage;
    friend class CDSMemQueue;
    friend class CDSEasyMemStream;
    uchar* data;

    CDSHeapBuffer(const CDSHeapBuffer&);
    CDSHeapBuffer& operator=(const CDSHeapBuffer&);

public:
    CDSHeapBuffer() : data(0) {}
    explicit CDSHeapBuffer(int bytes)
        : data(static_cast<uchar*>(dsAllocator.Allocate(bytes))) {}

    // !FUNC 0x00401520 BEGIN
    ~CDSHeapBuffer() {
        if (data)
            dsAllocator.Free(data);
    }
    // !FUNC 0x00401520 END

    uchar front() const { return *data; }
    uchar* get() const { return data; }

    // !FUNC 0x004134f0 BEGIN
    void clear() {
        if (data)
            dsAllocator.Free(data);
        data = 0;
    }
    // !FUNC 0x004134f0 END

    void allocate(uint bytes) {
        clear();
        data = static_cast<uchar*>(dsAllocator.Allocate(bytes));
    }

    void resize(uint bytes) {
        data = static_cast<uchar*>(dsAllocator.Reallocate(data, bytes));
    }

    uchar* detach() {
        uchar* released = data;
        data = 0;
        return released;
    }

    void reset(uchar* replacement) {
        if (data)
            dsAllocator.Free(data);
        data = replacement;
    }

    void take(CDSHeapBuffer& other) {
        reset(other.detach());
    }
};

STATIC_ASSERT(sizeof(CDSHeapBuffer) == 4);

#endif
