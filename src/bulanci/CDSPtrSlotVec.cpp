#include "CDSPtrSlotVec.h"
#include "CDSArray.h"

CDSPtrSlotVec registeredResources;

void CDSPtrSlotVec::MemMoveDword(void** destination, void* const* source, int length) {
    if (destination < source) {
        for (int i = 0; i < length; ++i)
            destination[i] = source[i];
    } else {
        for (int i = length - 1; i >= 0; --i)
            destination[i] = source[i];
    }
}

void CDSPtrSlotVec::CDSPtrSlotVec_Resize(int newCount) {
    int previous = Capacity();
    if (newCount > previous) {
        entries = static_cast<void**>(dsAllocator.Reallocate(entries, newCount * sizeof(*entries)));
        CDSArray<void*>::ConstructElements(entries + previous, newCount - previous);
        count = newCount;
    } else if (newCount < previous) {
        CDSArray<void*>::ReleaseRange(entries + newCount, previous - newCount);
        entries = static_cast<void**>(dsAllocator.Reallocate(entries, newCount * sizeof(*entries)));
        count = newCount;
    }
}

void CDSPtrSlotVec::AssignFromDesc(const CDSPtrSlotVec& source) {
    CDSPtrSlotVec_Resize(source.Capacity());
    if (count)
        MemMoveDword(entries, source.entries, Capacity());
}
