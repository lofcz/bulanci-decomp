#pragma once

#include <globals.h>
#include "CDSFilterStream.h"
#include "CDSChain.h"
#include "CDSCriticalSection.h"

class CDSSafeStream : public CDSObject, public IDSStream,
                      public IDSReferenced, public IDSClonable {
    static CDSInterfaceLink streamLink;
    static CDSInterfaceLink referencedLink;
    static CDSInterfaceLink clonableLink;

    CDSChain threadSlices;
    CDSCriticalSection criticalSection;
    CDsString name;
public:
    enum { ClassId = 0x48 };
    static ClassRegEntry classInfo;

    static void* CreateObject();
    virtual CDSObject* GetOwner() { return this; }
    virtual void ReleaseObject() { ReleaseRef(); }
    virtual void LockRegion(LONGLONG, LONGLONG) { RaiseUnsupportedOperation(LockError); }
    virtual void UnlockRegion(LONGLONG, LONGLONG) { RaiseUnsupportedOperation(UnlockError); }
    explicit CDSSafeStream(IDSStream* stream);
    virtual ClassRegEntry* GetObjectClassTable();
    virtual void Close();
    virtual ~CDSSafeStream();
    virtual void WriteBytes(const void* buffer, uint size);
    virtual void Flush();
    virtual void SetSize(LONGLONG size);
    void ClearThreadSlices();
    virtual CDSObject* Clone();
    CDSSafeStream();
    IDSStream* GetThreadSlice();
    void RegisterThreadSlice(IDSStream* stream);
    virtual void ReadBytes(void* buffer, uint size);
    virtual void Seek(LONGLONG offset, int origin);
    virtual LONGLONG TellPosition();
    virtual LONGLONG GetSize();
    virtual CDsString GetStreamName();
};

C_ASSERT(sizeof(CDSSafeStream) == 0x48);
