#include "CDSTrackVector.h"
#include "CDSSimpleException.h"
#include "CDSAllocator.h"
#include <new>

// !FUNC 0x004397e0 BEGIN
void CDSTrackVector::MoveTail(TrackEntry* destination, const TrackEntry* source, int count) {
    if (destination < source) {
        for (int i = 0; i < count; ++i)
            destination[i] = source[i];
    } else {
        for (int i = count - 1; i >= 0; --i)
            destination[i] = source[i];
    }
}
// !FUNC 0x004397e0 END

// !FUNC 0x00439730 BEGIN
int CDSTrackVector::Find(const TrackEntry* key, Compare compare, int length) const {
    if (length == -1)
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
// !FUNC 0x00439730 END

// !FUNC 0x00439900 BEGIN
void CDSTrackVector::EnsureCapacity(int requested) {
    if (capacity < requested) {
        if (!growth)
            CDSSimpleException::CDSSimpleException_Throw(CDSSimpleException::CollectionError,
                                                        CDSSimpleException::CannotGrow);
        Resize((requested / growth + 1) * growth);
    }
}
// !FUNC 0x00439900 END

// !FUNC 0x00439a70 BEGIN
int CDSTrackVector::InsertAt(const TrackEntry& entry, int index) {
    EnsureCapacity(count + 1);
    if (count - index)
        MoveTail(entries + index + 1, entries + index, count - index);
    entries[index] = entry;
    ++count;
    return index;
}
// !FUNC 0x00439a70 END

// !FUNC 0x00439bd0 BEGIN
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
// !FUNC 0x00439bd0 END

// !FUNC 0x004398b0 BEGIN
template<>
void CDSArray<TrackEntry>::Resize(int requested) {
    if (requested > capacity) {
        entries = static_cast<TrackEntry*>(DAT_004b7c94.Reallocate(entries, requested * sizeof(*entries)));
        for (int i = capacity; i < requested; ++i)
            new (entries + i) TrackEntry;
        capacity = requested;
    } else if (requested < capacity) {
        for (int i = requested; i < capacity; ++i)
            entries[i].~TrackEntry();
        entries = static_cast<TrackEntry*>(DAT_004b7c94.Reallocate(entries, requested * sizeof(*entries)));
        capacity = requested;
    }
}
// !FUNC 0x004398b0 END
