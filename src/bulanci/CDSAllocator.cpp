#include "CDSAllocator.h"
#include "CDSMemoryException.h"
#include <malloc.h>

// !FUNC 0x0047c900 BEGIN
CDSAllocator dsAllocator;
// !FUNC 0x0047c900 END

// !FUNC 0x0047e700 BEGIN
// !FUNC 0x0047e700 END

// !FUNC 0x0042f6f0 BEGIN
void* CDSAllocator::Allocate(size_t bytes) {
    void* buffer = malloc(bytes);
    if (!buffer)
        CDSMemoryException::ThrowBadAlloc(bytes);
    return buffer;
}
// !FUNC 0x0042f6f0 END

// !FUNC 0x0042f720 BEGIN
void CDSAllocator::Free(void* buffer) {
    free(buffer);
}
// !FUNC 0x0042f720 END

// !FUNC 0x0042f730 BEGIN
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
// !FUNC 0x0042f730 END
