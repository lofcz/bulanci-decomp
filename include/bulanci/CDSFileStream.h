#ifndef BULANCI_CDS_FILE_STREAM_H
#define BULANCI_CDS_FILE_STREAM_H

#include "CDSFilterStream.h"

class CDSFileStream : public CDSObject::VirtualBase, public IDSReferenced,
                      public IDSStream, public IDSClonable {
    CDsString name;
    HANDLE handle;

public:
    CDSFileStream() : handle(reinterpret_cast<HANDLE>(-1)) {}
    virtual CDSObject* GetOwner();
    // !DECL 0x00401540 BEGIN
    /* 401540 */ CDSFileStream(CDsString path, uint mode);
    // !DECL 0x00401540 END
    // !DECL 0x00401630 BEGIN
    /* 401630 */ virtual char** GetObjectClassTable();
    // !DECL 0x00401630 END
    // !DECL 0x00401640 BEGIN
    /* 401640 */ virtual void Close();
    // !DECL 0x00401640 END
    // !DECL 0x00401660 BEGIN
    /* 401660 */ virtual void ReleaseObject();
    // !DECL 0x00401660 END
    // !DECL 0x004016c0 BEGIN
    /* 4016C0 */ virtual ~CDSFileStream();
    // !DECL 0x004016c0 END
    // !DECL 0x00401740 BEGIN
    /* 401740 */ virtual CDsString GetStreamName();
    // !DECL 0x00401740 END
    // !DECL 0x004333e0 BEGIN
    /* 4333E0 */ void CloseFileHandle();
    // !DECL 0x004333e0 END
    // !DECL 0x00433400 BEGIN
    /* 433400 */ virtual void ReadBytes(void* buffer, uint size);
    // !DECL 0x00433400 END
    // !DECL 0x00433470 BEGIN
    /* 433470 */ virtual void WriteBytes(const void* buffer, uint size);
    // !DECL 0x00433470 END
    // !DECL 0x004334c0 BEGIN
    /* 4334C0 */ virtual void LockRegion(longlong offset, longlong size);
    // !DECL 0x004334c0 END
    // !DECL 0x00433510 BEGIN
    /* 433510 */ virtual void UnlockRegion(longlong offset, longlong size);
    // !DECL 0x00433510 END
    // !DECL 0x00433560 BEGIN
    /* 433560 */ virtual void Seek(longlong offset, int origin);
    // !DECL 0x00433560 END
    // !DECL 0x004335e0 BEGIN
    /* 4335E0 */ virtual void SetSize(longlong size);
    // !DECL 0x004335e0 END
    // !DECL 0x00433660 BEGIN
    /* 433660 */ virtual longlong GetSize();
    // !DECL 0x00433660 END
    // !DECL 0x004336c0 BEGIN
    /* 4336C0 */ virtual longlong TellPosition();
    // !DECL 0x004336c0 END
    // !DECL 0x00433720 BEGIN
    /* 433720 */ virtual void Flush();
    // !DECL 0x00433720 END
    // !DECL 0x00433750 BEGIN
    /* 433750 */ void Open(CDsString path, uint mode);
    // !DECL 0x00433750 END
    // !DECL 0x00433880 BEGIN
    /* 433880 */ static void* CreateObject();
    // !DECL 0x00433880 END
    // !DECL 0x004338d0 BEGIN
    /* 4338D0 */ virtual CDSObject* Clone();
    // !DECL 0x004338d0 END
};

STATIC_ASSERT(sizeof(CDSFileStream) == 0x20);

#endif
