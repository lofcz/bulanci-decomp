#ifndef BULANCI_CDS_ARRAY_H
#define BULANCI_CDS_ARRAY_H

#include "CDSAllocator.h"
#include <new>

template<class T>
struct CDSArray {
    T* entries;
    int capacity;

    CDSArray() : entries(0), capacity(0) {}

    static void ConstructElements(T* first, int count);
    static void ReleaseRange(T* first, int count);
    void Resize(int requested);
};

template<class T>
void CDSArray<T>::ConstructElements(T* first, int count) {
    while (count--) {
        new (first) T;
        ++first;
    }
}

template<class T>
void CDSArray<T>::ReleaseRange(T* first, int count) {
    for (int i = 0; i < count; ++i)
        first[i].~T();
}

template<class T>
void CDSArray<T>::Resize(int requested) {
    if (requested > capacity) {
        entries = static_cast<T*>(dsAllocator.Reallocate(entries, requested * sizeof(T)));
        ConstructElements(entries + capacity, requested - capacity);
        capacity = requested;
    } else if (requested < capacity) {
        ReleaseRange(entries + requested, capacity - requested);
        entries = static_cast<T*>(dsAllocator.Reallocate(entries, requested * sizeof(T)));
        capacity = requested;
    }
}

#endif
