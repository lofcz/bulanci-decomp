#include "CDynPtrArray.h"

// !PROLOGUE BEGIN
#include "CDSSimpleException.h"
// !PROLOGUE END

// !FUNC 0x004010f0 BEGIN
/* 4010F0-40118E 0009E */
// src: reasoned from the sorted and unsorted searches used by 407E20.
int CDynPtrArray::Find(void* const* key, Compare compare, int length) const {
    if (length == -1)
        length = count;
    if (!compare) {
        for (int i = 0; i < length; ++i) {
            if (entries[i] == *key)
                return i;
        }
        return -1;
    }

    int first = 0;
    int last = length - 1;
    int found = 0;
    while (first <= last) {
        int middle = (first + last) >> 1;
        int order = compare(entries + middle, key);
        // Q14: The nonnegative branch comes first, updating the upper bound.
        if (order >= 0) {
            last = middle - 1;
            if (order == 0)
                found = 1;
        } else {
            first = middle + 1;
        }
    }
    // Missing keys encode the insertion point as its bitwise complement.
    return found ? first : -1 - first;
}
// !FUNC 0x004010f0 END

// !FUNC 0x00401d30 BEGIN
/* 401D30-401D6B 0003B */
// src: reasoned from the allocation checks in 4072B0 and 407E20.
void CDynPtrArray::EnsureCapacity(int capacity) {
    if (static_cast<int>(count) < capacity) {
        if (!growth)
            CDSSimpleException::CDSSimpleException_Throw(CDSSimpleException::CollectionError, CDSSimpleException::CannotGrow);
        CDSPtrSlotVec_Resize((static_cast<uint>(capacity) / growth + 1) * growth);
    }
}
// !FUNC 0x00401d30 END

// !FUNC 0x004046c0 BEGIN
/* 4046C0-4046F5 00035 */
// src: reasoned from the overlapping slot move and the size decrement.
void CDynPtrArray::RemoveRange(int index, int length) {
    int end = index + length;
    if (end < size)
        MemMoveDword(entries + index, entries + end, size - end);
    size -= length;
}
// !FUNC 0x004046c0 END

// !FUNC 0x00406300 BEGIN
/* 406300-406332 00032 */
// src: reasoned from the single-slot removal at 406329.
void CDynPtrArray::Remove(void* entry, Compare compare) {
    int index = IndexOf(entry, compare);
    if (index >= 0)
        RemoveRange(index, 1);
}
// !FUNC 0x00406300 END

// !FUNC 0x004072b0 BEGIN
/* 4072B0-4072F2 00042 */
// src: reasoned from the two ordered insertion paths in 407E20.
int CDynPtrArray::InsertAt(void* entry, int index) {
    EnsureCapacity(size + 1);
    // Q14: Test the tail length directly, as in the move below.
    if (size - index)
        MemMoveDword(&entries[index + 1], &entries[index], size - index);
    entries[index] = entry;
    ++size;
    return index;
}
// !FUNC 0x004072b0 END

// !FUNC 0x00407e20 BEGIN
/* 407E20-407EBE 0009E */
// src: reasoned from the ordered insertions and the append in 41BFF8.
int CDynPtrArray::Insert(void* entry, Compare compare, bool allowDuplicates) {
    int index;
    if (!allowDuplicates || compare)
        index = IndexOf(entry, compare);
    // Q14: The unsorted append comes before the ordered insertion.
    if (!compare) {
        if (allowDuplicates || index < 0) {
            EnsureCapacity(size + 1);
            entries[size] = entry;
            return size++;
        }
    } else if (index < 0 || allowDuplicates) {
        return InsertAt(entry, index < 0 ? -1 - index : index);
    }
    return -1;
}
// !FUNC 0x00407e20 END

// !FUNC 0x00436f20 BEGIN
/* 436F20-436F40 00020 */
void CDynPtrArray::AssignFromDesc(const CDynPtrArray& source) {
    size = 0;
    CDSPtrSlotVec::AssignFromDesc(source);
    size = source.size;
}
// !FUNC 0x00436f20 END
