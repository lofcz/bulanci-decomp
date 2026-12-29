#pragma once

#include "IDSStream.h"

class CDSFilterStream : public CDSObject, public IDSReferenced,
                        public IDSStream, public IDSClonable {
    static CDSInterfaceLink referencedLink;
    static CDSInterfaceLink streamLink;
    static CDSInterfaceLink clonableLink;

    longlong sourcePosition;
    longlong startOffset;
    longlong endOffset;
    CDSStreamRef source;
public:
    enum { ClassId = 9 };
    static ClassRegEntry classInfo;

    CDSFilterStream() {}
    virtual CDSObject* GetOwner() { return this; }
    virtual void ReleaseObject() { ReleaseRef(); }
    virtual void Flush();
    virtual longlong GetSize();
    virtual ClassRegEntry* GetObjectClassTable();
    virtual longlong TellPosition();
    virtual CDsString GetStreamName();
    void ReleaseInnerStream();
    virtual void ReadBytes(void* buffer, uint size);
    virtual void WriteBytes(const void* buffer, uint size);
    virtual void Seek(longlong offset, int origin);
    virtual void LockRegion(longlong offset, longlong size);
    virtual void UnlockRegion(longlong offset, longlong size);
    static void* CreateObject();
    virtual ~CDSFilterStream();
    virtual void Close();
    void BindSource(IDSStream* stream, longlong start, longlong end);
    virtual void SetSize(longlong size);
    CDSFilterStream(IDSStream* stream, longlong start, longlong end);
    virtual CDSObject* Clone();
};

STATIC_ASSERT(sizeof(CDSFilterStream) == 0x38);
