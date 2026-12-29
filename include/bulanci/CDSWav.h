#ifndef BULANCI_CDS_WAV_H
#define BULANCI_CDS_WAV_H

#include "IDSAudioSource.h"
#include "IDSStream.h"
#include "CDSDSPtr.h"

class CDSWav : public CDSObject, public IDSAudioSource, public IDSReferenced, public CDSDSPtr {
protected:
    CDSStreamRef source;
    longlong dataOffset;

public:
    enum { ClassId = 0x29 };

    // !DECL 0x0043b9f0 BEGIN
    static void* CreateObject();
    // !DECL 0x0043b9f0 END
    virtual CDSObject* GetOwner() { return this; }
    // !DECL 0x0043ba30 BEGIN
    virtual void GetSourceInfo();
    // !DECL 0x0043ba30 END
    virtual void Close(void*) {}
    // !DECL 0x0041a550 BEGIN
    // !DECL 0x0041a550 END
    // !DECL 0x0041a520 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x0041a520 END
    // !DECL 0x0041a530 BEGIN
    // !DECL 0x0041a530 END
    // !DECL 0x0041a540 BEGIN
    // !DECL 0x0041a540 END
    // !DECL 0x0041bbe0 BEGIN
    // !DECL 0x0041bbe0 END
    // !DECL 0x00433040 BEGIN
    virtual void ReleaseObject();
    // !DECL 0x00433040 END
    // !DECL 0x00433070 BEGIN
    // !DECL 0x00433070 END
    // !DECL 0x004330a0 BEGIN
    // !DECL 0x004330a0 END
    // !DECL 0x0043b950 BEGIN
    virtual void* Open();
    // !DECL 0x0043b950 END
    // !DECL 0x0043b960 BEGIN
    virtual void Read(void** handle, void* buffer, uint size);
    // !DECL 0x0043b960 END
};

STATIC_ASSERT(sizeof(CDSWav) == 0x30);

#endif
