#ifndef BULANCI_CDS_COLLECTION_H
#define BULANCI_CDS_COLLECTION_H

#include "IDSStreamable.h"

extern ClassRegEntry collectionClass;

class CDSCollection : public CDSObject, public IDSStreamable {
public:
    enum { ClassId = 0x57, DefaultGrowth = 32, NotFound = -1 };
    typedef int (__cdecl *Compare)(const void*, const void*);

    void** items;
    int count;
    int capacity;
    int growth;

    CDSCollection() : items(0), count(0), capacity(0), growth(DefaultGrowth) {}
    static void* CreateObject();
    void*& operator[](int index) { return items[index]; }
    void* const& operator[](int index) const { return items[index]; }
    virtual void ReleaseObject() { delete this; }
    virtual CDSObject* GetOwner() { return this; }

    // !DECL 0x00401230 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x00401230 END
    // !DECL 0x00401240 BEGIN
    // !DECL 0x00401240 END
    // !DECL 0x00401270 BEGIN
    // !DECL 0x00401270 END
    // !DECL 0x00431000 BEGIN
    void CDSCollection_Resize(int size, bool release);
    // !DECL 0x00431000 END
    // !DECL 0x00431070 BEGIN
    void EnsureCapacity(int size);
    // !DECL 0x00431070 END
    // !DECL 0x004310b0 BEGIN
    int Insert(void* item, int index);
    // !DECL 0x004310b0 END
    // !DECL 0x00431100 BEGIN
    void Remove(int index, int amount, bool release);
    // !DECL 0x00431100 END
    // !DECL 0x00431210 BEGIN
    virtual void Serialize(IDSStream* stream);
    // !DECL 0x00431210 END
    // !DECL 0x00431260 BEGIN
    virtual ~CDSCollection();
    // !DECL 0x00431260 END
    // !DECL 0x00431360 BEGIN
    virtual void Deserialize(IDSStream* stream);
    // !DECL 0x00431360 END

    // !DECL 0x00431170 BEGIN
    int CDSCollection_FindKeyIndex(void* key, Compare compare);
    // !DECL 0x00431170 END
    // !DECL 0x004312c0 BEGIN
    int CDSCollection_InsertKeyed(void* key, Compare compare, bool allowDuplicate);
    // !DECL 0x004312c0 END
};

STATIC_ASSERT(sizeof(CDSCollection) == 0x18);

#endif
