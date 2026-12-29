#pragma once

#include "CDSAllocator.h"

class CDSHeapBuffer {
    uchar* data;

    CDSHeapBuffer(const CDSHeapBuffer&);
    CDSHeapBuffer& operator=(const CDSHeapBuffer&);
public:
    CDSHeapBuffer() : data(0) {}
    explicit CDSHeapBuffer(int bytes)
        : data(static_cast<uchar*>(dsAllocator.Allocate(bytes))) {}

    ~CDSHeapBuffer() {
        if (data)
            dsAllocator.Free(data);
    }

    uchar front() const { return *data; }
    uchar* get() const { return data; }
    uchar& operator[](int index) const { return data[index]; }

    void clear() { reset(0); }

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
