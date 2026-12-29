#pragma once

#include <globals.h>

class CDSAllocator {
public:
    ~CDSAllocator() {}

    void* Allocate(size_t bytes);
    void Free(void* buffer);
    void* Reallocate(void* buffer, size_t bytes);

    template<class T>
    T* Allocate(size_t count = 1) {
        return static_cast<T*>(Allocate(count * sizeof(T)));
    }
};

extern CDSAllocator dsAllocator;
