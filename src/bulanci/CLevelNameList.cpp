#include "CLevelNameList.h"
#include "GameText.h"
#include "CDSSimpleException.h"

template void CDSArray<CDsString>::ConstructElements(CDsString*, int);
template void CDSArray<CDsString>::ReleaseRange(CDsString*, int);
template void CDSArray<CDsString>::Resize(int);

void CLevelNameList::MoveTail(CDsString* destination, const CDsString* source, int count) {
    if (destination < source) {
        for (int i = 0; i < count; ++i)
            destination[i] = source[i];
    } else {
        for (int i = count - 1; i >= 0; --i)
            destination[i] = source[i];
    }
}

int CLevelNameList::Find(const CDsString* key, Compare compare, int length) const {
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

int CLevelNameList::IndexOf(CDsString key, Compare compare) const {
    return Find(&key, compare, count);
}

void CLevelNameList::EnsureCapacity(int requested) {
    if (capacity < requested) {
        if (!growth)
            CDSSimpleException::CDSSimpleException_Throw(CDSSimpleException::CollectionError,
                                                        GameText::CannotAddItem);
        Resize((requested / growth + 1) * growth);
    }
}

int CLevelNameList::InsertAt(CDsString name, int index) {
    EnsureCapacity(count + 1);
    int tail = count - index;
    if (tail)
        MoveTail(entries + index + 1, entries + index, tail);
    entries[index] = name;
    ++count;
    return index;
}

int CLevelNameList::Add(CDsString name, Compare compare, bool allowDuplicates) {
    int index;
    if (!allowDuplicates || compare)
        index = IndexOf(name, compare);
    if (!compare) {
        if (!allowDuplicates && index >= 0)
            return NotFound;
        EnsureCapacity(count + 1);
        entries[count] = name;
        return count++;
    }
    if (index >= 0 && !allowDuplicates)
        return NotFound;
    return InsertAt(name, index < 0 ? NotFound - index : index);
}
