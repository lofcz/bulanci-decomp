#pragma once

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
    template<class T>
    T* Get(int index) const { return static_cast<T*>(items[index]); }

    virtual void ReleaseObject() { delete this; }
    virtual CDSObject* GetOwner() { return this; }

    virtual ClassRegEntry* GetObjectClassTable();
    void CDSCollection_Resize(int size, bool release);
    void EnsureCapacity(int size);
    int Insert(void* item, int index);
    void Remove(int index, int amount, bool release);
    virtual void Serialize(IDSStream* stream);
    virtual ~CDSCollection();
    virtual void Deserialize(IDSStream* stream);

    int CDSCollection_FindKeyIndex(void* key, Compare compare);
    int CDSCollection_InsertKeyed(void* key, Compare compare, bool allowDuplicate);
};

STATIC_ASSERT(sizeof(CDSCollection) == 0x18);
