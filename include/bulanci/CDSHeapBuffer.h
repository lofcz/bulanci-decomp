#ifndef BULANCI_CDS_HEAP_BUFFER_H
#define BULANCI_CDS_HEAP_BUFFER_H

#include "CDSAllocator.h"

// The unwind action at 0x4798e0 frees the temporary allocation through
// the same one-pointer owner used for a stream's backing buffer.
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
        : data(static_cast<uchar*>(DAT_004b7c94.Allocate(bytes))) {}

    // !FUNC 0x00401520 BEGIN
    /* 401520-401532 00012 */
    ~CDSHeapBuffer() {
        if (data)
            DAT_004b7c94.Free(data);
    }
    // !FUNC 0x00401520 END

    uchar front() const { return *data; }
    uchar* get() const { return data; }

    // !FUNC 0x004134f0 BEGIN
    /* 4134F0-41350C 0001C */
    void clear() {
        if (data)
            DAT_004b7c94.Free(data);
        data = 0;
    }
    // !FUNC 0x004134f0 END

    void allocate(uint bytes) {
        clear();
        data = static_cast<uchar*>(DAT_004b7c94.Allocate(bytes));
    }

    void resize(uint bytes) {
        data = static_cast<uchar*>(DAT_004b7c94.Reallocate(data, bytes));
    }

    void take(CDSHeapBuffer& other) {
        uchar* replacement = other.data;
        other.data = 0;
        if (data)
            DAT_004b7c94.Free(data);
        data = replacement;
    }
};

STATIC_ASSERT(sizeof(CDSHeapBuffer) == 4);

#endif
