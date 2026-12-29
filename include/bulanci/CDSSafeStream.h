#ifndef BULANCI_CDS_SAFE_STREAM_H
#define BULANCI_CDS_SAFE_STREAM_H

#include <globals.h>
#include "CDSFilterStream.h"
#include "CDSChain.h"
#include "CDSCriticalSection.h"

class CDSSafeStream : public CDSObject, public IDSStream,
                      public IDSReferenced, public IDSClonable {
    CDSChain threadSlices;
    CDSCriticalSection criticalSection;
    CDsString name;

public:
    enum { ClassId = 0x48 };

    // !DECL 0x004470a0 BEGIN
    static void* CreateObject();
    // !DECL 0x004470a0 END
    virtual CDSObject* GetOwner() { return this; }
    virtual void ReleaseObject() { ReleaseRef(); }
    virtual void LockRegion(longlong, longlong) { RaiseUnsupportedOperation(LockError); }
    virtual void UnlockRegion(longlong, longlong) { RaiseUnsupportedOperation(UnlockError); }
    // !DECL 0x00433ab0 BEGIN
    explicit CDSSafeStream(IDSStream* stream);
    // !DECL 0x00433ab0 END
    // !DECL 0x00433b60 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x00433b60 END
    // !DECL 0x00433b70 BEGIN
    virtual void Close();
    // !DECL 0x00433b70 END
    // !DECL 0x00433b90 BEGIN
    // !DECL 0x00433b90 END
    // !DECL 0x00433ba0 BEGIN
    // !DECL 0x00433ba0 END
    // !DECL 0x00433bb0 BEGIN
    // !DECL 0x00433bb0 END
    // !DECL 0x00433bc0 BEGIN
    virtual ~CDSSafeStream();
    // !DECL 0x00433bc0 END
    // !DECL 0x00433c90 BEGIN
    // !DECL 0x00433c90 END
    // !DECL 0x00433d70 BEGIN
    // !DECL 0x00433d70 END
    // !DECL 0x00446c00 BEGIN
    virtual void WriteBytes(const void* buffer, uint size);
    // !DECL 0x00446c00 END
    // !DECL 0x00446c10 BEGIN
    virtual void Flush();
    // !DECL 0x00446c10 END
    // !DECL 0x00446c20 BEGIN
    virtual void SetSize(longlong size);
    // !DECL 0x00446c20 END
    // !DECL 0x00446c30 BEGIN
    void ClearThreadSlices();
    // !DECL 0x00446c30 END
    // !DECL 0x00446ca0 BEGIN
    virtual CDSObject* Clone();
    // !DECL 0x00446ca0 END
    // !DECL 0x00446d30 BEGIN
    CDSSafeStream();
    // !DECL 0x00446d30 END
    // !DECL 0x00446d90 BEGIN
    IDSStream* GetThreadSlice();
    // !DECL 0x00446d90 END
    // !DECL 0x00446ea0 BEGIN
    void RegisterThreadSlice(IDSStream* stream);
    // !DECL 0x00446ea0 END
    // !DECL 0x00446f90 BEGIN
    virtual void ReadBytes(void* buffer, uint size);
    // !DECL 0x00446f90 END
    // !DECL 0x00446fb0 BEGIN
    virtual void Seek(longlong offset, int origin);
    // !DECL 0x00446fb0 END
    // !DECL 0x00446fe0 BEGIN
    virtual longlong TellPosition();
    // !DECL 0x00446fe0 END
    // !DECL 0x00447000 BEGIN
    virtual longlong GetSize();
    // !DECL 0x00447000 END
    // !DECL 0x00447020 BEGIN
    virtual CDsString GetStreamName();
    // !DECL 0x00447020 END
};

STATIC_ASSERT(sizeof(CDSSafeStream) == 0x48);

#endif
