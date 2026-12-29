#ifndef BULANCI_CDS_TRACK_VECTOR_H
#define BULANCI_CDS_TRACK_VECTOR_H

#include <globals.h>
#include "CDSArray.h"

class IDSVideoSource;

struct TrackEntry {
    uint cursor;
    IDSVideoSource* track;
};

// !DECL 0x004398b0 BEGIN
template<> void CDSArray<TrackEntry>::Resize(int requested);
// !DECL 0x004398b0 END

class CDSTrackVector : public CDSArray<TrackEntry> {
    CDSTrackVector(const CDSTrackVector&);
    CDSTrackVector& operator=(const CDSTrackVector&);

public:
    enum { NotFound = -1 };
    typedef int (__cdecl *Compare)(const TrackEntry*, const TrackEntry*);
    int count;
    uint growth;

    CDSTrackVector() : count(0), growth(8) {}
    void Clear() { count = 0; }
    TrackEntry& operator[](int index) { return entries[index]; }
    const TrackEntry& operator[](int index) const { return entries[index]; }

    // !DECL 0x004397e0 BEGIN
    static void MoveTail(TrackEntry* destination, const TrackEntry* source, int count);
    // !DECL 0x004397e0 END

    // !DECL 0x00439730 BEGIN
    int Find(const TrackEntry* key, Compare compare, int length) const;
    // !DECL 0x00439730 END

    // !DECL 0x00439900 BEGIN
    void EnsureCapacity(int requested);
    // !DECL 0x00439900 END

    // !DECL 0x00439a70 BEGIN
    int InsertAt(const TrackEntry& entry, int index);
    // !DECL 0x00439a70 END

    // !DECL 0x00439bc0 BEGIN
    ~CDSTrackVector() {
        Clear();
        Resize(0);
    }
    // !DECL 0x00439bc0 END

    // !DECL 0x00439bd0 BEGIN
    int Add(const TrackEntry& entry, Compare compare, bool allowDuplicates);
    // !DECL 0x00439bd0 END
};
STATIC_ASSERT(sizeof(CDSTrackVector) == 16);
#endif
