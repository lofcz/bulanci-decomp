#pragma once

#include "CDSFilterStream.h"

class CDSFileStream : public CDSObject, public IDSReferenced,
                      public IDSStream, public IDSClonable {
    static CDSInterfaceLink referencedLink;
    static CDSInterfaceLink streamLink;
    static CDSInterfaceLink clonableLink;

    CDsString name;
    HANDLE handle;
public:
    enum { ClassId = 3 };
    static ClassRegEntry classInfo;

    CDSFileStream() : handle(INVALID_HANDLE_VALUE) {}
    virtual CDSObject* GetOwner();
    CDSFileStream(CDsString path, uint mode);
    virtual ClassRegEntry* GetObjectClassTable();
    virtual void Close();
    virtual void ReleaseObject();
    virtual ~CDSFileStream();
    virtual CDsString GetStreamName();
    void CloseFileHandle();
    virtual void ReadBytes(void* buffer, uint size);
    virtual void WriteBytes(const void* buffer, uint size);
    virtual void LockRegion(longlong offset, longlong size);
    virtual void UnlockRegion(longlong offset, longlong size);
    virtual void Seek(longlong offset, int origin);
    virtual void SetSize(longlong size);
    virtual longlong GetSize();
    virtual longlong TellPosition();
    virtual void Flush();
    void Open(CDsString path, uint mode);
    static void* CreateObject();
    virtual CDSObject* Clone();
};

STATIC_ASSERT(sizeof(CDSFileStream) == 0x20);
