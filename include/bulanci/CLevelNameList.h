#ifndef BULANCI_C_LEVEL_NAME_LIST_H
#define BULANCI_C_LEVEL_NAME_LIST_H

#include "CDsString.h"

class CLevelNameList {
    CLevelNameList(const CLevelNameList&);
    CLevelNameList& operator=(const CLevelNameList&);

public:
    typedef int (__cdecl *Compare)(const CDsString*, const CDsString*);

    CDsString* entries;
    int capacity;
    int count;
    uint growth;

    CLevelNameList() : entries(0), capacity(0), count(0), growth(8) {}
    // Clearing the list keeps its constructed string slots for reuse.
    void Clear() { count = 0; }

    // !DECL 0x00412f40 BEGIN
    static void MoveTail(CDsString* destination, const CDsString* source, int count);
    // !DECL 0x00412f40 END
    // !DECL 0x00413410 BEGIN
    static void ConstructElements(CDsString* first, int count);
    // !DECL 0x00413410 END
    // !DECL 0x00413440 BEGIN
    int Find(const CDsString* key, Compare compare, int length) const;
    // !DECL 0x00413440 END
    // !DECL 0x00413c70 BEGIN
    int IndexOf(CDsString key, Compare compare) const;
    // !DECL 0x00413c70 END
    // !DECL 0x004144c0 BEGIN
    static void ReleaseRange(CDsString* first, int count);
    // !DECL 0x004144c0 END
    void Resize(int requested);
    // !DECL 0x00414730 BEGIN
    void EnsureCapacity(int requested);
    // !DECL 0x00414730 END
    // !DECL 0x00414870 BEGIN
    int InsertAt(CDsString name, int index);
    // !DECL 0x00414870 END
    // !DECL 0x00414910 BEGIN
    ~CLevelNameList();
    // !DECL 0x00414910 END
    // !DECL 0x00414920 BEGIN
    int Add(CDsString name, Compare compare, bool allowDuplicates);
    // !DECL 0x00414920 END
};

STATIC_ASSERT(sizeof(CLevelNameList) == 16);

#endif
