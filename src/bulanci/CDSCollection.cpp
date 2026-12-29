#include "CDSCollection.h"
#include "_Globals.h"
#include "CDSSimpleException.h"
#include <string.h>

// !FUNC 0x00401230 BEGIN
/* 401230-401236 00006 */
uchar* CDSCollection::CDSCollection_GetTypeInfo() {
    return reinterpret_cast<uchar*>(&DAT_004b7d60);
}
// !FUNC 0x00401230 END

// !FUNC 0x00401240 BEGIN
/* 401240-40125E 0001E */
void* CDSCollection::CDSCollection_ScalarDeletingDtor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00401240 END

// !FUNC 0x00401270 BEGIN
/* 401270-401278 00008 */
uchar CDSCollection::CDSCollection_ScalarDeletingDtorThunk(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00401270 END

// !FUNC 0x0042fd40 BEGIN
/* 42FD40-42FDD1 00091 */
void* CDSCollection::CDSCollection_DeserializeElement(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0042fd40 END

// !FUNC 0x0042fdd1 BEGIN
/* 42FDD1-42FDE4 00013 */
uchar CDSCollection::Catch_0042fdd1() { STUB_BODY(); return 0; }
// !FUNC 0x0042fdd1 END

// !FUNC 0x0042ff20 BEGIN
/* 42FF20-42FF83 00063 */
uchar CDSCollection::CDSCollection_SerializeElement(uint* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0042ff20 END

// !FUNC 0x00431000 BEGIN
/* 431000-431064 00064 */
void CDSCollection::CDSCollection_Resize(int size, bool release) {
    if (size == capacity)
        return;
    if (count > size) {
        if (release) {
            for (int i = count - 1; i >= size && items[i]; --i) {
                CDSObject* item = static_cast<CDSObject*>(items[i]);
                item->objectVtable->release(item);
            }
        }
        count = size;
    }
    _Globals* allocator = reinterpret_cast<_Globals*>(&DAT_004b7c94);
    items = static_cast<void**>(allocator->Runtime_ReallocOrThrow(items, size * sizeof(void*)));
    capacity = size;
}
// !FUNC 0x00431000 END

// !FUNC 0x00431070 BEGIN
void CDSCollection::EnsureCapacity(int size) {
    if (size > capacity) {
        if (growth <= 0)
            CDSSimpleException::CDSSimpleException_Throw(11, 13);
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
/* 431210-43125D 0004D */
void CDSCollection::CDSCollection_Save(int* param_1) { STUB_BODY(); }
// !FUNC 0x00431210 END

// !FUNC 0x00431260 BEGIN
/* 431260-4312BD 0005D */
uchar CDSCollection::CDSCollection_ctor(void* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00431260 END

// !FUNC 0x00431360 BEGIN
/* 431360-431421 000C1 */
void CDSCollection::CDSCollection_Load(uchar param_1) { STUB_BODY(); }
// !FUNC 0x00431360 END

// !FUNC 0x00431170 BEGIN
/* 431170-431205 00095 */
int CDSCollection::CDSCollection_FindKeyIndex(void* key, Compare compare) {
    if (!compare) {
        for (int i = 0; i < count; ++i)
            if (items[i] == key)
                return i;
        return -1;
    }

    int low = 0, high = count - 1;
    int found = 0;
    while (low <= high) {
        int middle = (low + high) >> 1;
        int order = compare(&items[middle], &key);
        if (order >= 0) {
            high = middle - 1;
            if (order == 0)
                found = 1;
        } else {
            low = middle + 1;
        }
    }
    return found ? low : -1 - low;
}
// !FUNC 0x00431170 END

// !FUNC 0x004312c0 BEGIN
/* 4312C0-431351 00091 */
int CDSCollection::CDSCollection_InsertKeyed(void* key, Compare compare, bool allowDuplicate) {
    int index;
    if (!allowDuplicate || compare)
        index = CDSCollection_FindKeyIndex(key, compare);
    if (!compare) {
        if (!allowDuplicate && index >= 0)
            return -1;
        EnsureCapacity(count + 1);
        items[count] = key;
        return count++;
    }
    if (index >= 0 && !allowDuplicate)
        return -1;
    return Insert(key, index < 0 ? -1 - index : index);
}
// !FUNC 0x004312c0 END

