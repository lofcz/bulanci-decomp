#ifndef BULANCI_C_LEVEL_NAME_LIST_H
#define BULANCI_C_LEVEL_NAME_LIST_H

#include "CDsString.h"
#include "CDSArray.h"

class CLevelNameList : public CDSArray<CDsString> {
    CLevelNameList(const CLevelNameList&);
    CLevelNameList& operator=(const CLevelNameList&);

public:
    enum { DefaultGrowth = 8, NotFound = -1, AllSlots = -1 };

    typedef int (__cdecl *Compare)(const CDsString*, const CDsString*);

    int count;
    uint growth;

    CLevelNameList() : count(0), growth(DefaultGrowth) {}

    void Clear() { count = 0; }

    static void MoveTail(CDsString* destination, const CDsString* source, int count);
    int Find(const CDsString* key, Compare compare, int length) const;
    int IndexOf(CDsString key, Compare compare) const;
    void EnsureCapacity(int requested);
    int InsertAt(CDsString name, int index);
    ~CLevelNameList() { Clear(); Resize(0); }
    int Add(CDsString name, Compare compare, bool allowDuplicates);
};

STATIC_ASSERT(sizeof(CLevelNameList) == 16);

#endif
