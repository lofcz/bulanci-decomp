#pragma once

#include "CDsString.h"
#include "CDSArray.h"

class CLevelGuidList : public CDSArray<CDsString> {
    CLevelGuidList(const CLevelGuidList&);
    CLevelGuidList& operator=(const CLevelGuidList&);

public:
    enum { DefaultGrowth = 8, NotFound = -1, AllSlots = -1 };

    typedef int (__cdecl *Compare)(const CDsString*, const CDsString*);

    int count;
    uint growth;

    CLevelGuidList() : count(0), growth(DefaultGrowth) {}

    void Clear() { count = 0; }

    static void MoveTail(CDsString* destination, const CDsString* source, int count);
    int Find(const CDsString* key, Compare compare, int length) const;
    int IndexOf(CDsString key, Compare compare) const;
    void EnsureCapacity(int requested);
    int InsertAt(CDsString guid, int index);
    ~CLevelGuidList() {
        Clear();
        Resize(0);
    }
    int Add(CDsString guid, Compare compare, bool allowDuplicates);
};

C_ASSERT(sizeof(CLevelGuidList) == 16);
