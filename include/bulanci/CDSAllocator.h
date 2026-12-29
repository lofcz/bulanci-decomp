#pragma once

#include <globals.h>

class CDSAllocator {
public:
    ~CDSAllocator() {}

    void* Allocate(size_t bytes);
    void Free(void* buffer);
    void* Reallocate(void* buffer, size_t bytes);
};

extern CDSAllocator dsAllocator;
