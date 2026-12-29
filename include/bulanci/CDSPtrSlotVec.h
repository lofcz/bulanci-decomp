#pragma once

#include <globals.h>

class CDSPtrSlotVec {
    CDSPtrSlotVec(const CDSPtrSlotVec&);
    CDSPtrSlotVec& operator=(const CDSPtrSlotVec&);
public:
    void** entries;
    uint count;

    CDSPtrSlotVec() : entries(0), count(0) {}
    explicit CDSPtrSlotVec(int capacity) : entries(0), count(0) {
        CDSPtrSlotVec_Resize(capacity);
    }
    ~CDSPtrSlotVec() { CDSPtrSlotVec_Resize(0); }

    int Capacity() const { return static_cast<int>(count); }

    void** Data() { return entries; }
    void*& operator[](int index) { return entries[index]; }
    void* const& operator[](int index) const { return entries[index]; }

    template<class T>
    T* Get(int index) const { return static_cast<T*>(entries[index]); }

    static void MemMoveDword(void** destination, void* const* source, int length);
    void CDSPtrSlotVec_Resize(int newCount);
    void AssignFromDesc(const CDSPtrSlotVec& source);
};

STATIC_ASSERT(sizeof(CDSPtrSlotVec) == 8);
