#ifndef BULANCI_CDS_ARRAY_H
#define BULANCI_CDS_ARRAY_H

template<class T>
struct CDSArray {
    T* entries;
    int capacity;
    CDSArray() : entries(0), capacity(0) {}
    // !DECL 0x00413410 BEGIN
    static void ConstructElements(T* first, int count);
    // !DECL 0x00413410 END
    // !DECL 0x004144c0 BEGIN
    static void ReleaseRange(T* first, int count);
    // !DECL 0x004144c0 END
    // !DECL 0x004146b0 BEGIN
    void Resize(int requested);
    // !DECL 0x004146b0 END
};

#endif
