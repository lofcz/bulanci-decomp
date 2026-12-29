#include "CDSAllocator.h"
#include "CDSMemoryException.h"
#include <malloc.h>

// !FUNC 0x0042f6f0 BEGIN
/* 42F6F0-42F715 00025 */
void* CDSAllocator::Allocate(size_t size) {
    void* buffer = malloc(size);
    if (!buffer)
        CDSMemoryException::ThrowBadAlloc(size);
    return buffer;
}
// !FUNC 0x0042f6f0 END

// !FUNC 0x0042f720 BEGIN
/* 42F720-42F72E 0000E */
void CDSAllocator::Free(void* buffer) {
    free(buffer);
}
// !FUNC 0x0042f720 END

// !FUNC 0x0042f730 BEGIN
/* 42F730-42F77C 0004C */
void* CDSAllocator::Reallocate(void* buffer, size_t size) {
    if (!size) {
        if (buffer)
            Free(buffer);
        return 0;
    }
    if (buffer) {
        void* resized = realloc(buffer, size);
        if (!resized)
            CDSMemoryException::ThrowBadAlloc(size);
        return resized;
    }
    return Allocate(size);
}
// !FUNC 0x0042f730 END
