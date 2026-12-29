#ifndef BULANCI_CDS_PTR_SLOT_VEC_H
#define BULANCI_CDS_PTR_SLOT_VEC_H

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

    static void MemMoveDword(void** destination, void* const* source, int length);
    void CDSPtrSlotVec_Resize(int newCount);
    void AssignFromDesc(const CDSPtrSlotVec& source);
};

STATIC_ASSERT(sizeof(CDSPtrSlotVec) == 8);

#endif
