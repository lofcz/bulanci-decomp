#pragma once

#include "IDSStream.h"

class CDSFilterStream : public CDSObject, public IDSReferenced,
                        public IDSStream, public IDSClonable {
    static CDSInterfaceLink referencedLink;
    static CDSInterfaceLink streamLink;
    static CDSInterfaceLink clonableLink;

    LONGLONG sourcePosition;
    LONGLONG startOffset;
    LONGLONG endOffset;
    CDSStreamRef source;
public:
    enum { ClassId = 9 };
    static ClassRegEntry classInfo;

    CDSFilterStream() {}
    virtual CDSObject* GetOwner() { return this; }
    virtual void ReleaseObject() { ReleaseRef(); }
    virtual void Flush();
    virtual LONGLONG GetSize();
    virtual ClassRegEntry* GetObjectClassTable();
    virtual LONGLONG TellPosition();
    virtual CDsString GetStreamName();
    void ReleaseInnerStream();
    virtual void ReadBytes(void* buffer, uint size);
    virtual void WriteBytes(const void* buffer, uint size);
    virtual void Seek(LONGLONG offset, int origin);
    virtual void LockRegion(LONGLONG offset, LONGLONG size);
    virtual void UnlockRegion(LONGLONG offset, LONGLONG size);
    static void* CreateObject();
    virtual ~CDSFilterStream();
    virtual void Close();
    void BindSource(IDSStream* stream, LONGLONG start, LONGLONG end);
    virtual void SetSize(LONGLONG size);
    CDSFilterStream(IDSStream* stream, LONGLONG start, LONGLONG end);
    virtual CDSObject* Clone();
};

C_ASSERT(sizeof(CDSFilterStream) == 0x38);
