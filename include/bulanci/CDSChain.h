#pragma once

#include "CDSChained.h"

class CDSChain : public CDSObject, public IDSStreamable {
    static CDSInterfaceLink streamableLink;

    CDSChained* tail;
    CDSChained** childIndex;
    int count;

    void ReleaseIndex();

public:
    enum { ClassId = 0x4f };
    static ClassRegEntry classInfo;
    typedef int (__cdecl *Compare)(const void*, const void*);

    static void* CreateObject();
    CDSChain() : tail(0), childIndex(0), count(0) {}
    int Count() const { return count; }
    virtual void ReleaseObject() { delete this; }
    CDSChained* GetFirst();
    CDSChained* GetLast();
    CDSChained* GetPrevious(CDSChained* current);
    CDSChained* GetNext(CDSChained* current);
    virtual ClassRegEntry* GetObjectClassTable();
    virtual CDSObject* GetOwner();
    virtual void Deserialize(IDSStream* stream);
    virtual void Serialize(IDSStream* stream);
    virtual ~CDSChain();

    CDSChained* GetChild(int position);
    void RemoveListNode(CDSChained* node, bool release);
    void Prepend(CDSChained* node);
    void Append(CDSChained* node);
    void InsertBefore(CDSChained* node, CDSChained* anchor);
    void MoveAfter(CDSChained* node, CDSChained* anchor);
    void MoveBefore(CDSChained* node, CDSChained* anchor);
    void ClearChildren(bool release = true);
    void Sort(Compare compare);
};

C_ASSERT(sizeof(CDSChain) == 0x14);
