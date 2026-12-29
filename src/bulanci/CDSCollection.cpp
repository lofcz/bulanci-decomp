#include "CDSCollection.h"
#include "GameText.h"
#include "CDSClassRegistry.h"
#include "CDSAllocator.h"
#include "IDSStream.h"
#include "CDSSimpleException.h"
#include <string.h>

// !FUNC 0x0047cb90 BEGIN
ClassRegEntry collectionClass(CDSCollection::ClassId, &objectClass, CDSCollection::CreateObject);
// !FUNC 0x0047cb90 END

// !FUNC 0x0047e7f0 BEGIN
// !FUNC 0x0047e7f0 END

// !FUNC 0x0047cbc0 BEGIN
CDSInterfaceLink collectionStreamable(&collectionClass, &streamableInterface,
    CastClassInterface<CDSCollection, IDSStreamable>);
// !FUNC 0x0047cbc0 END

// !FUNC 0x0047e800 BEGIN
// !FUNC 0x0047e800 END

void* CDSCollection::CreateObject() {
    return new CDSCollection;
}

// !FUNC 0x00401230 BEGIN
ClassRegEntry* CDSCollection::GetObjectClassTable() {
    return &collectionClass;
}
// !FUNC 0x00401230 END

// !FUNC 0x00401240 BEGIN
// !FUNC 0x00401240 END

// !FUNC 0x00401270 BEGIN
// !FUNC 0x00401270 END

// !FUNC 0x00431000 BEGIN
void CDSCollection::CDSCollection_Resize(int size, bool release) {
    if (size == capacity)
        return;
    if (count > size) {
        if (release) {
            for (int i = count - 1; i >= size && items[i]; --i)
                static_cast<CDSObject*>(items[i])->ReleaseObject();
        }
        count = size;
    }
    items = static_cast<void**>(dsAllocator.Reallocate(items, size * sizeof(*items)));
    capacity = size;
}
// !FUNC 0x00431000 END

// !FUNC 0x00431070 BEGIN
void CDSCollection::EnsureCapacity(int size) {
    if (size > capacity) {
        if (growth <= 0)
            CDSSimpleException::CDSSimpleException_Throw(
                CDSSimpleException::CollectionError, GameText::CannotAddItem);
        CDSCollection_Resize((size / growth + 1) * growth, true);
    }
}
// !FUNC 0x00431070 END

// !FUNC 0x004310b0 BEGIN
int CDSCollection::Insert(void* item, int index) {
    EnsureCapacity(count + 1);
    if (count == index)
        memmove(items + index + 1, items + index, (count - index) * sizeof(*items));
    items[index] = item;
    ++count;
    return index;
}
// !FUNC 0x004310b0 END

// !FUNC 0x00431210 BEGIN
void CDSCollection::Serialize(IDSStream* stream) {
    stream->WriteBytes(&count, sizeof(count));
    stream->WriteBytes(&growth, sizeof(growth));
    for (int i = 0; i < count; ++i)
        stream->WriteObject(static_cast<CDSObject*>(items[i]));
}
// !FUNC 0x00431210 END

// !FUNC 0x00431260 BEGIN
CDSCollection::~CDSCollection() {
    CDSCollection_Resize(0, true);
}
// !FUNC 0x00431260 END

// !FUNC 0x00431360 BEGIN
void CDSCollection::Deserialize(IDSStream* stream) {
    CDSCollection_Resize(0, true);
    int size;
    stream->ReadBytes(&size, sizeof(size));
    stream->ReadBytes(&growth, sizeof(growth));
    try {
        CDSCollection_Resize(size, true);
        int remaining = size;
        while (remaining--) {
            items[count] = stream->ReadObject();
            ++count;
        }
    } catch (CDSException*) {
        CDSCollection_Resize(0, true);
        throw;
    }
}
// !FUNC 0x00431360 END

// !FUNC 0x00431170 BEGIN
int CDSCollection::CDSCollection_FindKeyIndex(void* key, Compare compare) {
    if (!compare) {
        for (int i = 0; i < count; ++i)
            if (items[i] == key)
                return i;
        return NotFound;
    }

    int low = 0;
    int high = count - 1;
    BOOL found = FALSE;
    while (low <= high) {
        int middle = (low + high) >> 1;
        int order = compare(&items[middle], &key);
        if (order >= 0) {
            high = middle - 1;
            if (order == 0)
                found = TRUE;
        } else {
            low = middle + 1;
        }
    }
    return found ? low : NotFound - low;
}
// !FUNC 0x00431170 END

// !FUNC 0x004312c0 BEGIN
int CDSCollection::CDSCollection_InsertKeyed(void* key, Compare compare, bool allowDuplicate) {
    int index;
    if (!allowDuplicate || compare)
        index = CDSCollection_FindKeyIndex(key, compare);
    if (!compare) {
        if (!allowDuplicate && index >= 0)
            return NotFound;
        EnsureCapacity(count + 1);
        items[count] = key;
        return count++;
    }
    if (index >= 0 && !allowDuplicate)
        return NotFound;
    return Insert(key, index < 0 ? NotFound - index : index);
}
// !FUNC 0x004312c0 END

// !FUNC 0x00431100 BEGIN
void CDSCollection::Remove(int index, int amount, bool release) {
    if (release) {
        for (int i = index + amount - 1; i >= index && items[i]; --i)
            static_cast<CDSObject*>(items[i])->ReleaseObject();
    }
    int end = index + amount;
    if (end < count)
        memmove(items + index, items + end, (count - end) * sizeof(*items));
    count -= amount;
}
// !FUNC 0x00431100 END
