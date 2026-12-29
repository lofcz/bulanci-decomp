#pragma once

#include "IDSStreamable.h"

class CDSChained : public CDSObject, public IDSStreamable {
    static CDSInterfaceLink streamableLink;

    void Link(CDSChained*& leftNext, CDSChained*& rightPrevious);

protected:
    CDSChained* previous;
    CDSChained* next;

public:
    enum { ClassId = 0x50 };
    static ClassRegEntry classInfo;

    static void* CreateObject();
    CDSChained() : previous(0), next(0) {}
    CDSChained* NextLink() const { return next; }
    CDSChained* PreviousLink() const { return previous; }
    virtual void ReleaseObject() { delete this; }
    virtual CDSObject* GetOwner() { return this; }
    virtual void Deserialize(IDSStream*) {}
    virtual void Serialize(IDSStream*) {}
    virtual ClassRegEntry* GetObjectClassTable();

    virtual ~CDSChained();

    void Unlink();
    void InsertAfter(CDSChained* anchor);
    void InsertBefore(CDSChained* anchor);
    void MoveAfter(CDSChained* anchor);
    void MoveBefore(CDSChained* anchor);
};

C_ASSERT(sizeof(CDSChained) == 0x10);
