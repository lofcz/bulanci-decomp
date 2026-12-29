#include "CDSPtrSlotVec.h"
#include "CDSAllocator.h"

// !PROLOGUE BEGIN
#include "_Globals.h"
STATIC_ASSERT(sizeof(CDSPtrSlotVec) == 8);

static inline void ResizeStorage(CDSPtrSlotVec* slots, int count) {
    slots->entries = static_cast<void**>(dsAllocator.Reallocate(slots->entries, count * sizeof(void*)));
    slots->count = count;
}
// !PROLOGUE END

// !FUNC 0x0047c740 BEGIN
/* 47C740-47C74C 0000C */
CDSPtrSlotVec registeredResources;
// !FUNC 0x0047c740 END

// !FUNC 0x0047e6f0 BEGIN
/* 47E6F0-47E6FD 0000D */
// Generated exit callback for the application resource slots.
// !FUNC 0x0047e6f0 END

// !FUNC 0x00403240 BEGIN
/* 403240-403292 00052 */
void CDSPtrSlotVec::MemMoveDword(void** destination, void* const* source, int length) {
    if (destination < source) {
        for (int i = 0; i < length; ++i)
            destination[i] = source[i];
    } else {
        for (int i = length - 1; i >= 0; --i)
            destination[i] = source[i];
    }
}
// !FUNC 0x00403240 END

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

// !FUNC 0x00436d20 BEGIN
/* 436D20-436D4C 0002C */
void CDSPtrSlotVec::AssignFromDesc(const CDSPtrSlotVec& source) {
    CDSPtrSlotVec_Resize(source.count);
    if (count)
        MemMoveDword(entries, source.entries, count);
}
// !FUNC 0x00436d20 END
