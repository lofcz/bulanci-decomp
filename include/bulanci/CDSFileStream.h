#ifndef BULANCI_CDS_FILE_STREAM_H
#define BULANCI_CDS_FILE_STREAM_H

#include "CDSFilterStream.h"

class CDSFileStream : public CDSObject, public IDSReferenced,
                      public IDSStream, public IDSClonable {
    CDsString name;
    HANDLE handle;

public:
    enum { ClassId = 3 };

    CDSFileStream() : handle(INVALID_HANDLE_VALUE) {}
    virtual CDSObject* GetOwner();
    // !DECL 0x00401540 BEGIN
    CDSFileStream(CDsString path, uint mode);
    // !DECL 0x00401540 END
    // !DECL 0x00401630 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x00401630 END
    // !DECL 0x00401640 BEGIN
    virtual void Close();
    // !DECL 0x00401640 END
    // !DECL 0x00401660 BEGIN
    virtual void ReleaseObject();
    // !DECL 0x00401660 END
    // !DECL 0x004016c0 BEGIN
    virtual ~CDSFileStream();
    // !DECL 0x004016c0 END
    // !DECL 0x00401740 BEGIN
    virtual CDsString GetStreamName();
    // !DECL 0x00401740 END
    // !DECL 0x004333e0 BEGIN
    void CloseFileHandle();
    // !DECL 0x004333e0 END
    // !DECL 0x00433400 BEGIN
    virtual void ReadBytes(void* buffer, uint size);
    // !DECL 0x00433400 END
    // !DECL 0x00433470 BEGIN
    virtual void WriteBytes(const void* buffer, uint size);
    // !DECL 0x00433470 END
    // !DECL 0x004334c0 BEGIN
    virtual void LockRegion(longlong offset, longlong size);
    // !DECL 0x004334c0 END
    // !DECL 0x00433510 BEGIN
    virtual void UnlockRegion(longlong offset, longlong size);
    // !DECL 0x00433510 END
    // !DECL 0x00433560 BEGIN
    virtual void Seek(longlong offset, int origin);
    // !DECL 0x00433560 END
    // !DECL 0x004335e0 BEGIN
    virtual void SetSize(longlong size);
    // !DECL 0x004335e0 END
    // !DECL 0x00433660 BEGIN
    virtual longlong GetSize();
    // !DECL 0x00433660 END
    // !DECL 0x004336c0 BEGIN
    virtual longlong TellPosition();
    // !DECL 0x004336c0 END
    // !DECL 0x00433720 BEGIN
    virtual void Flush();
    // !DECL 0x00433720 END
    // !DECL 0x00433750 BEGIN
    void Open(CDsString path, uint mode);
    // !DECL 0x00433750 END
    // !DECL 0x00433880 BEGIN
    static void* CreateObject();
    // !DECL 0x00433880 END
    // !DECL 0x004338d0 BEGIN
    virtual CDSObject* Clone();
    // !DECL 0x004338d0 END
};

STATIC_ASSERT(sizeof(CDSFileStream) == 0x20);

#endif
