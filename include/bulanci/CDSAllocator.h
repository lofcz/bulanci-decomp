#ifndef BULANCI_CDS_ALLOCATOR_H
#define BULANCI_CDS_ALLOCATOR_H

#include <globals.h>

class CDSAllocator {
public:
    ~CDSAllocator() {}

    // !DECL 0x0042f6f0 BEGIN
    /* 42F6F0 */ void* Allocate(size_t size);
    // !DECL 0x0042f6f0 END
    // !DECL 0x0042f720 BEGIN
    /* 42F720 */ void Free(void* buffer);
    // !DECL 0x0042f720 END
    // !DECL 0x0042f730 BEGIN
    /* 42F730 */ void* Reallocate(void* buffer, size_t size);
    // !DECL 0x0042f730 END
};

#endif
