#ifndef BULANCI_CDS_FILTER_STREAM_H
#define BULANCI_CDS_FILTER_STREAM_H

#include "IDSStream.h"

class __declspec(novtable) IDSClonable : public IDSInterface {
public:
    enum { InterfaceId = 2 };

    // !DECL 0x00401610 BEGIN
    virtual CDSClassRegistry* GetInterfaceTypeInfo();
    // !DECL 0x00401610 END
    virtual CDSObject* Clone() = 0;
};

class CDSFilterStream : public CDSObject, public IDSReferenced,
                        public IDSStream, public IDSClonable {
    longlong sourcePosition;
    longlong startOffset;
    longlong endOffset;
    CDSStreamRef source;

public:
    enum { ClassId = 9 };

    CDSFilterStream() {}
    virtual CDSObject* GetOwner() { return this; }
    virtual void ReleaseObject() { ReleaseRef(); }
    // !DECL 0x0042ff90 BEGIN
    virtual void Flush();
    // !DECL 0x0042ff90 END
    // !DECL 0x0042ffa0 BEGIN
    virtual longlong GetSize();
    // !DECL 0x0042ffa0 END
    // !DECL 0x00430080 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x00430080 END
    // !DECL 0x00430090 BEGIN
    virtual longlong TellPosition();
    // !DECL 0x00430090 END
    // !DECL 0x004300a0 BEGIN
    // !DECL 0x004300a0 END
    // !DECL 0x004300b0 BEGIN
    // !DECL 0x004300b0 END
    // !DECL 0x004300c0 BEGIN
    // !DECL 0x004300c0 END
    // !DECL 0x004300d0 BEGIN
    virtual CDsString GetStreamName();
    // !DECL 0x004300d0 END
    // !DECL 0x00430400 BEGIN
    void ReleaseInnerStream();
    // !DECL 0x00430400 END
    // !DECL 0x00430420 BEGIN
    virtual void ReadBytes(void* buffer, uint size);
    // !DECL 0x00430420 END
    // !DECL 0x00430490 BEGIN
    virtual void WriteBytes(const void* buffer, uint size);
    // !DECL 0x00430490 END
    // !DECL 0x00430500 BEGIN
    virtual void Seek(longlong offset, int origin);
    // !DECL 0x00430500 END
    // !DECL 0x004305c0 BEGIN
    virtual void LockRegion(longlong offset, longlong size);
    // !DECL 0x004305c0 END
    // !DECL 0x00430640 BEGIN
    virtual void UnlockRegion(longlong offset, longlong size);
    // !DECL 0x00430640 END
    // !DECL 0x00430b40 BEGIN
    static void* CreateObject();
    // !DECL 0x00430b40 END
    // !DECL 0x00430b90 BEGIN
    virtual ~CDSFilterStream();
    // !DECL 0x00430b90 END
    // !DECL 0x00430c10 BEGIN
    virtual void Close();
    // !DECL 0x00430c10 END
    // !DECL 0x00430c30 BEGIN
    // !DECL 0x00430c30 END
    // !DECL 0x00430ca0 BEGIN
    void BindSource(IDSStream* stream, longlong start, longlong end);
    // !DECL 0x00430ca0 END
    // !DECL 0x00430d00 BEGIN
    virtual void SetSize(longlong size);
    // !DECL 0x00430d00 END
    // !DECL 0x00430dd0 BEGIN
    CDSFilterStream(IDSStream* stream, longlong start, longlong end);
    // !DECL 0x00430dd0 END
    // !DECL 0x00430f40 BEGIN
    virtual CDSObject* Clone();
    // !DECL 0x00430f40 END
};

STATIC_ASSERT(sizeof(CDSFilterStream) == 0x38);

#endif
