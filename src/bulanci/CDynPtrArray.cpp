#include "CDynPtrArray.h"
#include "GameText.h"
#include "CDSSimpleException.h"

int CDynPtrArray::Find(void* const* key, Compare compare, int length) const {
    if (length == AllSlots)
        length = Capacity();
    if (!compare) {
        for (int i = 0; i < length; ++i) {
            if (entries[i] == *key)
                return i;
        }
        return NotFound;
    }

    int first = 0;
    int last = length - 1;
    BOOL found = FALSE;
    while (first <= last) {
        int middle = (first + last) >> 1;
        int order = compare(entries + middle, key);
        if (order >= 0) {
            last = middle - 1;
            if (order == 0)
                found = TRUE;
        } else {
            first = middle + 1;
        }
    }
    return found ? first : NotFound - first;
}

void CDynPtrArray::EnsureCapacity(int requested) {
    if (Capacity() < requested) {
        if (!growth)
            CDSSimpleException::CDSSimpleException_Throw(CDSSimpleException::CollectionError,
                                                        GameText::CannotAddItem);
        CDSPtrSlotVec_Resize((requested / growth + 1) * growth);
    }
}

void CDynPtrArray::RemoveRange(int index, int length) {
    int end = index + length;
    if (end < size)
        MemMoveDword(entries + index, entries + end, size - end);
    size -= length;
}

void CDynPtrArray::Remove(void* entry, Compare compare) {
    int index = IndexOf(entry, compare);
    if (index >= 0)
        RemoveRange(index, 1);
}

int CDynPtrArray::InsertAt(void* entry, int index) {
    EnsureCapacity(size + 1);
    if (size - index)
        MemMoveDword(&entries[index + 1], &entries[index], size - index);
    entries[index] = entry;
    ++size;
    return index;
}

int CDynPtrArray::Insert(void* entry, Compare compare, bool allowDuplicates) {
    int index;
    if (!allowDuplicates || compare)
        index = IndexOf(entry, compare);
    if (!compare) {
        if (allowDuplicates || index < 0) {
            EnsureCapacity(size + 1);
            entries[size] = entry;
            return size++;
        }
    } else if (index < 0 || allowDuplicates) {
        return InsertAt(entry, index < 0 ? NotFound - index : index);
    }
    return NotFound;
}

void CDynPtrArray::AssignFromDesc(const CDynPtrArray& source) {
    Clear();
    CDSPtrSlotVec::AssignFromDesc(source);
    size = source.size;
}
