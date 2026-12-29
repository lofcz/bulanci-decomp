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
        return -1;
    }

    int low = 0;
    int high = length - 1;
    int found = 0;
    while (low <= high) {
        int mid = (low + high) >> 1;
        int order = compare(entries + mid, key);
        if (order >= 0) {
            high = mid - 1;
            if (order == 0)
                found = 1;
        } else {
            low = mid + 1;
        }
    }
    // A miss encodes the insertion position as its bitwise complement.
    return found ? low : -1 - low;
}
// !FUNC 0x00439730 END

// !FUNC 0x00439900 BEGIN
void CDSTrackVector::EnsureCapacity(int requested) {
    if (capacity < requested) {
        if (!growth)
            CDSSimpleException::CDSSimpleException_Throw(11, 13);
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
            return -1;
        EnsureCapacity(count + 1);
        entries[count] = entry;
        return count++;
    }
    if (index >= 0 && !allowDuplicates)
        return -1;
    return InsertAt(entry, index < 0 ? -1 - index : index);
}
// !FUNC 0x00439bd0 END

// !FUNC 0x004398b0 BEGIN
template<>
void CDSArray<TrackEntry>::Resize(int requested) {
    if (requested > capacity) {
        entries = static_cast<TrackEntry*>(DAT_004b7c94.Reallocate(entries, requested * sizeof(TrackEntry)));
        for (int i = capacity; i < requested; ++i)
            new (entries + i) TrackEntry;
        capacity = requested;
    } else if (requested < capacity) {
        for (int i = requested; i < capacity; ++i)
            entries[i].~TrackEntry();
        entries = static_cast<TrackEntry*>(DAT_004b7c94.Reallocate(entries, requested * sizeof(TrackEntry)));
        capacity = requested;
    }
}
// !FUNC 0x004398b0 END
