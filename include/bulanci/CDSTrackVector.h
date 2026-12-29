#ifndef BULANCI_CDS_TRACK_VECTOR_H
#define BULANCI_CDS_TRACK_VECTOR_H

#include <globals.h>
#include "CDSArray.h"

class IDSVideoSource;

struct TrackEntry {
    uint cursor;
    IDSVideoSource* track;
};

class CDSTrackVector : public CDSArray<TrackEntry> {
    CDSTrackVector(const CDSTrackVector&);
    CDSTrackVector& operator=(const CDSTrackVector&);

public:
    enum { DefaultGrowth = 8, NotFound = -1, AllSlots = -1 };
    typedef int (__cdecl *Compare)(const TrackEntry*, const TrackEntry*);
    int count;
    uint growth;

    CDSTrackVector() : count(0), growth(DefaultGrowth) {}
    void Clear() { count = 0; }
    TrackEntry& operator[](int index) { return entries[index]; }
    const TrackEntry& operator[](int index) const { return entries[index]; }

    static void MoveTail(TrackEntry* destination, const TrackEntry* source, int count);

    int Find(const TrackEntry* key, Compare compare, int length) const;

    void EnsureCapacity(int requested);

    int InsertAt(const TrackEntry& entry, int index);

    ~CDSTrackVector() {
        Clear();
        Resize(0);
    }

    int Add(const TrackEntry& entry, Compare compare, bool allowDuplicates);
};
STATIC_ASSERT(sizeof(CDSTrackVector) == 16);
#endif
