#include "CDSPtrSlotVec.h"

// !PROLOGUE BEGIN
#include "_Globals.h"
STATIC_ASSERT(sizeof(CDSPtrSlotVec) == 8);

static inline void ResizeStorage(CDSPtrSlotVec* slots, int count) {
    _Globals* allocator = reinterpret_cast<_Globals*>(&DAT_004b7c94);
    slots->entries = static_cast<void**>(allocator->Runtime_ReallocOrThrow(slots->entries, count * sizeof(void*)));
    slots->count = count;
}
// !PROLOGUE END

// !FUNC 0x00406340 BEGIN
/* 406340-40638F 0004F */
void CDSPtrSlotVec::CDSPtrSlotVec_Resize(int newCount) {
    // Q14: The two signed branches at 40634D and 40636E distinguish grow
    // from shrink even though pointer slots need no construction or cleanup.
    if (newCount > static_cast<int>(count))
        ResizeStorage(this, newCount);
    else if (newCount < static_cast<int>(count))
        ResizeStorage(this, newCount);
}
// !FUNC 0x00406340 END
