#ifndef BULANCI_CDS_CHAIN_H
#define BULANCI_CDS_CHAIN_H

#include "CDSChained.h"

class CDSChain : public CDSObject, public IDSStreamable {
    CDSChained* tail;
    CDSChained** childIndex;
    int count;

public:
    enum { ClassId = 0x4f };
    typedef int (__cdecl *Compare)(const void*, const void*);

    // !DECL 0x0042fa80 BEGIN
    static void* CreateObject();
    // !DECL 0x0042fa80 END
    CDSChain() : tail(0), childIndex(0), count(0) {}
    int Count() const { return count; }
    virtual void ReleaseObject() { delete this; }
    // !DECL 0x0042f7c0 BEGIN
    CDSChained* GetFirst();
    // !DECL 0x0042f7c0 END
    // !DECL 0x0042f7d0 BEGIN
    CDSChained* GetLast();
    // !DECL 0x0042f7d0 END
    // !DECL 0x0042f7e0 BEGIN
    CDSChained* GetPrevious(CDSChained* current);
    // !DECL 0x0042f7e0 END
    // !DECL 0x0042f920 BEGIN
    CDSChained* GetNext(CDSChained* current);
    // !DECL 0x0042f920 END
    // !DECL 0x00401200 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x00401200 END
    // !DECL 0x00401210 BEGIN
    // !DECL 0x00401210 END
    // !DECL 0x00401260 BEGIN
    // !DECL 0x00401260 END
    // !DECL 0x0041aa40 BEGIN
    // !DECL 0x0041aa40 END
    // !DECL 0x0042ac90 BEGIN
    virtual CDSObject* GetOwner();
    // !DECL 0x0042ac90 END
    // !DECL 0x0042fb70 BEGIN
    virtual void Deserialize(IDSStream* stream);
    // !DECL 0x0042fb70 END
    // !DECL 0x0042fc30 BEGIN
    virtual void Serialize(IDSStream* stream);
    // !DECL 0x0042fc30 END
    // !DECL 0x0042fcd0 BEGIN
    virtual ~CDSChain();
    // !DECL 0x0042fcd0 END

    // !DECL 0x0042f800 BEGIN
    void ReleaseIndex();
    // !DECL 0x0042f800 END
    // !DECL 0x0042f8b0 BEGIN
    CDSChained* CDSChain_GetChildAtIndex(int position);
    // !DECL 0x0042f8b0 END
    // !DECL 0x0042f940 BEGIN
    void RemoveListNode(CDSChained* node, bool release);
    // !DECL 0x0042f940 END
    // !DECL 0x0042f980 BEGIN
    void Prepend(CDSChained* node);
    // !DECL 0x0042f980 END
    // !DECL 0x0042f9b0 BEGIN
    void Append(CDSChained* node);
    // !DECL 0x0042f9b0 END
    // !DECL 0x0042f9d0 BEGIN
    void InsertBefore(CDSChained* node, CDSChained* anchor);
    // !DECL 0x0042f9d0 END
    // !DECL 0x0042fa20 BEGIN
    void MoveAfter(CDSChained* node, CDSChained* anchor);
    // !DECL 0x0042fa20 END
    // !DECL 0x0042fa50 BEGIN
    void MoveBefore(CDSChained* node, CDSChained* anchor);
    // !DECL 0x0042fa50 END
    // !DECL 0x0042fab0 BEGIN
    void ClearChildren(bool release);
    // !DECL 0x0042fab0 END
    // !DECL 0x0042fae0 BEGIN
    void Sort(Compare compare);
    // !DECL 0x0042fae0 END
};

STATIC_ASSERT(sizeof(CDSChain) == 0x14);

#endif
