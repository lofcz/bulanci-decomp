#ifndef BULANCI_CDS_CHAINED_H
#define BULANCI_CDS_CHAINED_H

#include "IDSStreamable.h"

class CDSChained : public CDSObject, public IDSStreamable {
protected:
    CDSChained* previous;
    CDSChained* next;

public:
    enum { ClassId = 0x50 };

    // !DECL 0x0042fca0 BEGIN
    static void* CreateObject();
    // !DECL 0x0042fca0 END
    CDSChained() : previous(0), next(0) {}
    CDSChained* NextLink() const { return next; }
    CDSChained* PreviousLink() const { return previous; }
    virtual void ReleaseObject() { delete this; }
    virtual CDSObject* GetOwner() { return this; }
    virtual void Deserialize(IDSStream*) {}
    virtual void Serialize(IDSStream*) {}
    // !DECL 0x004032c0 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x004032c0 END

    // !DECL 0x0042f8a0 BEGIN
    virtual ~CDSChained();
    // !DECL 0x0042f8a0 END
    // !DECL 0x00433dc0 BEGIN
    // !DECL 0x00433dc0 END
    // !DECL 0x00433dd0 BEGIN
    // !DECL 0x00433dd0 END

    // !DECL 0x0042f820 BEGIN
    void InsertAfter(CDSChained* anchor);
    // !DECL 0x0042f820 END
    // !DECL 0x0042f780 BEGIN
    void Link(CDSChained*& leftNext, CDSChained*& rightPrevious);
    // !DECL 0x0042f780 END
    // !DECL 0x0042f7a0 BEGIN
    void Unlink();
    // !DECL 0x0042f7a0 END
    // !DECL 0x0042f850 BEGIN
    void InsertBefore(CDSChained* anchor);
    // !DECL 0x0042f850 END
    // !DECL 0x0042f880 BEGIN
    void MoveAfter(CDSChained* anchor);
    // !DECL 0x0042f880 END
    // !DECL 0x0042f890 BEGIN
    void MoveBefore(CDSChained* anchor);
    // !DECL 0x0042f890 END
};

STATIC_ASSERT(sizeof(CDSChained) == 0x10);

#endif
