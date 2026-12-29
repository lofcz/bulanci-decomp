#include "CLevelGuidList.h"
#include "GameText.h"
#include "CDSSimpleException.h"

template void CDSArray<CDsString>::ConstructElements(CDsString*, int);
template void CDSArray<CDsString>::ReleaseRange(CDsString*, int);
template void CDSArray<CDsString>::Resize(int);

void CLevelGuidList::MoveTail(CDsString* destination, const CDsString* source, int count) {
    if (destination < source) {
        for (int i = 0; i < count; ++i)
            destination[i] = source[i];
    } else {
        for (int i = count - 1; i >= 0; --i)
            destination[i] = source[i];
    }
}

int CLevelGuidList::Find(const CDsString* key, Compare compare, int length) const {
    if (length == AllSlots)
        length = capacity;
    if (!compare) {
        for (int i = 0; i < length; ++i) {
            const CDsString& entry = entries[i];
            if (!entry.Compare(*key))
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

int CLevelGuidList::IndexOf(CDsString key, Compare compare) const {
    return Find(&key, compare, count);
}

void CLevelGuidList::EnsureCapacity(int requested) {
    if (capacity < requested) {
        if (!growth)
            CDSSimpleException::Throw(CDSSimpleException::CollectionError,
                                      GameText::CannotAddItem);
        Resize((requested / growth + 1) * growth);
    }
}

int CLevelGuidList::InsertAt(CDsString guid, int index) {
    EnsureCapacity(count + 1);
    int tail = count - index;
    if (tail)
        MoveTail(entries + index + 1, entries + index, tail);
    entries[index] = guid;
    ++count;
    return index;
}

int CLevelGuidList::Add(CDsString guid, Compare compare, bool allowDuplicates) {
    int index;
    if (!allowDuplicates || compare)
        index = IndexOf(guid, compare);
    if (!compare) {
        if (!allowDuplicates && index >= 0)
            return NotFound;
        EnsureCapacity(count + 1);
        entries[count] = guid;
        return count++;
    }
    if (index >= 0 && !allowDuplicates)
        return NotFound;
    return InsertAt(guid, index < 0 ? NotFound - index : index);
}
