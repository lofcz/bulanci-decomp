#include "CLevelNameList.h"
#include "CDSSimpleException.h"
#include "CDSAllocator.h"
#include <new>

// !FUNC 0x00412f40 BEGIN
void CLevelNameList::MoveTail(CDsString* destination, const CDsString* source, int count) {
    if (destination < source) {
        for (int i = 0; i < count; ++i)
            destination[i] = source[i];
    } else {
        for (int i = count - 1; i >= 0; --i)
            destination[i] = source[i];
    }
}
// !FUNC 0x00412f40 END

// !FUNC 0x00413410 BEGIN
template<class T>
void CDSArray<T>::ConstructElements(T* first, int count) {
    while (count--) {
        new (first) T;
        ++first;
    }
}
// !FUNC 0x00413410 END

// !FUNC 0x00413440 BEGIN
int CLevelNameList::Find(const CDsString* key, Compare compare, int length) const {
    if (length == -1)
        length = capacity;
    if (!compare) {
        for (int i = 0; i < length; ++i) {
            const CDsString& entry = entries[i];
            if (!entry.Compare(*key))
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
// !FUNC 0x00413440 END

// !FUNC 0x00413c70 BEGIN
int CLevelNameList::IndexOf(CDsString key, Compare compare) const {
    return Find(&key, compare, count);
}
// !FUNC 0x00413c70 END

// !FUNC 0x004144c0 BEGIN
template<class T>
void CDSArray<T>::ReleaseRange(T* first, int count) {
    for (int i = 0; i < count; ++i)
        first[i].~T();
}
// !FUNC 0x004144c0 END

// !FUNC 0x004146b0 BEGIN
template<class T>
void CDSArray<T>::Resize(int requested) {
    if (requested > capacity) {
        entries = static_cast<T*>(DAT_004b7c94.Reallocate(entries, requested * sizeof(T)));
        ConstructElements(entries + capacity, requested - capacity);
        capacity = requested;
    } else if (requested < capacity) {
        ReleaseRange(entries + requested, capacity - requested);
        entries = static_cast<T*>(DAT_004b7c94.Reallocate(entries, requested * sizeof(T)));
        capacity = requested;
    }
}
// !FUNC 0x004146b0 END

// !FUNC 0x00414730 BEGIN
void CLevelNameList::EnsureCapacity(int requested) {
    if (capacity < requested) {
        if (!growth)
            CDSSimpleException::CDSSimpleException_Throw(11, 13);
        Resize((requested / growth + 1) * growth);
    }
}
// !FUNC 0x00414730 END

// !FUNC 0x00414870 BEGIN
int CLevelNameList::InsertAt(CDsString name, int index) {
    EnsureCapacity(count + 1);
    int tail = count - index;
    if (tail)
        MoveTail(entries + index + 1, entries + index, tail);
    entries[index] = name;
    ++count;
    return index;
}
// !FUNC 0x00414870 END

// !FUNC 0x00414910 BEGIN
CLevelNameList::~CLevelNameList() {
    Clear();
    Resize(0);
}
// !FUNC 0x00414910 END

// !FUNC 0x00414920 BEGIN
int CLevelNameList::Add(CDsString name, Compare compare, bool allowDuplicates) {
    int index;
    if (!allowDuplicates || compare)
        index = IndexOf(name, compare);
    if (!compare) {
        if (!allowDuplicates && index >= 0)
            return -1;
        EnsureCapacity(count + 1);
        entries[count] = name;
        return count++;
    }
    if (index >= 0 && !allowDuplicates)
        return -1;
    return InsertAt(name, index < 0 ? -1 - index : index);
}
// !FUNC 0x00414920 END
