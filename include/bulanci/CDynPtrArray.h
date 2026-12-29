#ifndef BULANCI_C_DYN_PTR_ARRAY_H
#define BULANCI_C_DYN_PTR_ARRAY_H

#include "CDSPtrSlotVec.h"

class CDynPtrArray : public CDSPtrSlotVec {
public:
    enum { DefaultGrowth = 8, NotFound = -1, AllSlots = -1 };

    typedef int (__cdecl *Compare)(void* const* left, void* const* right);

    int size;
    uint growth;

    CDynPtrArray() : size(0), growth(DefaultGrowth) {}
    ~CDynPtrArray() { Clear(); }

    void Clear() { size = 0; }
    void*& operator[](int index) { return entries[index]; }
    void* const& operator[](int index) const { return entries[index]; }

    int Find(void* const* key, Compare compare, int length) const;
    int IndexOf(void* entry, Compare compare = NULL) const {
        return Find(&entry, compare, size);
    }
    void EnsureCapacity(int requested);
    void RemoveRange(int index, int length);
    void Remove(void* entry, Compare compare);
    int InsertAt(void* entry, int index);
    int Insert(void* entry, Compare compare, bool allowDuplicates);

    void AssignFromDesc(const CDynPtrArray& source);
};

STATIC_ASSERT(sizeof(CDynPtrArray) == 16);

#endif
