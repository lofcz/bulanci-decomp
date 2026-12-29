#include "CDSTrackVector.h"
#include "GameText.h"
#include "CDSSimpleException.h"

template void CDSArray<TrackEntry>::Resize(int);

void CDSTrackVector::MoveTail(TrackEntry* destination, const TrackEntry* source, int count) {
    if (destination < source) {
        for (int i = 0; i < count; ++i)
            destination[i] = source[i];
    } else {
        for (int i = count - 1; i >= 0; --i)
            destination[i] = source[i];
    }
}

int CDSTrackVector::Find(const TrackEntry* key, Compare compare, int length) const {
    if (length == AllSlots)
        length = capacity;
    if (!compare) {
        for (int i = 0; i < length; ++i) {
            const TrackEntry& entry = entries[i];
            if (entry.track == key->track)
                return i;
        }
        return NotFound;
    }

    int first = 0;
    int last = length - 1;
    BOOL found = FALSE;
    while (first <= last) {
        int middle = (first + last) >> 1;
        int comparison = compare(entries + middle, key);
        if (comparison >= 0) {
            last = middle - 1;
            if (comparison == 0)
                found = TRUE;
        } else {
            first = middle + 1;
        }
    }

    return found ? first : NotFound - first;
}

void CDSTrackVector::EnsureCapacity(int requested) {
    if (capacity < requested) {
        if (!growth)
            CDSSimpleException::CDSSimpleException_Throw(CDSSimpleException::CollectionError,
                                                        GameText::CannotAddItem);
        Resize((requested / growth + 1) * growth);
    }
}

int CDSTrackVector::InsertAt(const TrackEntry& entry, int index) {
    EnsureCapacity(count + 1);
    if (count - index)
        MoveTail(entries + index + 1, entries + index, count - index);
    entries[index] = entry;
    ++count;
    return index;
}

int CDSTrackVector::Add(const TrackEntry& entry, Compare compare, bool allowDuplicates) {
    int index;
    if (!allowDuplicates || compare)
        index = Find(&entry, compare, count);
    if (!compare) {
        if (!allowDuplicates && index >= 0)
            return NotFound;
        EnsureCapacity(count + 1);
        entries[count] = entry;
        return count++;
    }
    if (index >= 0 && !allowDuplicates)
        return NotFound;
    return InsertAt(entry, index < 0 ? NotFound - index : index);
}
