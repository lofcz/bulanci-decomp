#include "CDSAllocator.h"
#include "CDSMemoryException.h"
#include <malloc.h>

CDSAllocator dsAllocator;

void* CDSAllocator::Allocate(size_t bytes) {
    void* buffer = malloc(bytes);
    if (!buffer)
        CDSMemoryException::ThrowBadAlloc(bytes);
    return buffer;
}

void CDSAllocator::Free(void* buffer) {
    free(buffer);
}

void* CDSAllocator::Reallocate(void* buffer, size_t bytes) {
    if (!bytes) {
        if (buffer)
            Free(buffer);
        return 0;
    }
    if (buffer) {
        void* resized = realloc(buffer, bytes);
        if (!resized)
            CDSMemoryException::ThrowBadAlloc(bytes);
        return resized;
    }
    return Allocate(bytes);
}
