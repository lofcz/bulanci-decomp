#pragma once

#include "IDSStreamable.h"

class CDSChained : public CDSObject, public IDSStreamable {
    static CDSInterfaceLink streamableLink;

    CDSChained* previous;
    CDSChained* next;

    void Link(CDSChained*& leftNext, CDSChained*& rightPrevious);

public:
    DS_DECLARE_CLASS(CDSChained);

    CDSChained() : previous(0), next(0) {}
    bool IsLinked() const { return next != NULL; }
    CDSChained* NextLink() const { return next; }
    CDSChained* PreviousLink() const { return previous; }
    virtual void ReleaseObject() { delete this; }
    virtual CDSObject* GetOwner() { return this; }
    virtual void Deserialize(IDSStream*) {}
    virtual void Serialize(IDSStream*) {}

    virtual ~CDSChained();

    void Unlink();
    void InsertAfter(CDSChained* anchor);
    void InsertBefore(CDSChained* anchor);
    void MoveAfter(CDSChained* anchor);
    void MoveBefore(CDSChained* anchor);
};

C_ASSERT(sizeof(CDSChained) == 0x10);
