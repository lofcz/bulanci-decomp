#ifndef _C_D_S_FILTER_STREAM
#define _C_D_S_FILTER_STREAM

#include "IDSStream.h"

// The type descriptor at 0x4ae2b4 has no independent vtable.
class __declspec(novtable) IDSClonable : public IDSInterface {
public:
    // !DECL 0x00401610 BEGIN
    /* 401610 */ virtual uchar* GetInterfaceTypeInfo();
    // !DECL 0x00401610 END
    virtual CDSObject* Clone() = 0;
};

class CDSFilterStream : public CDSObject::VirtualBase, public IDSReferenced,
                        public IDSStream, public IDSClonable {
    longlong position;
    longlong origin;
    longlong limit;
    CDSStreamRef source;

public:
    virtual CDSObject* GetOwner() { return reinterpret_cast<CDSObject*>(this); }
    virtual void ReleaseObject() { ReleaseRef(); }
	// !DECL 0x0042ff90 BEGIN
	/* 42FF90 */ virtual void Flush();
	// !DECL 0x0042ff90 END
	// !DECL 0x0042ffa0 BEGIN
	/* 42FFA0 */ virtual longlong GetSize();
	// !DECL 0x0042ffa0 END
	// !DECL 0x00430080 BEGIN
	/* 430080 */ virtual char** GetObjectClassTable();
	// !DECL 0x00430080 END
	// !DECL 0x00430090 BEGIN
	/* 430090 */ virtual longlong TellPosition();
	// !DECL 0x00430090 END
	// !DECL 0x004300d0 BEGIN
	/* 4300D0 */ virtual CDsString GetStreamName();
	// !DECL 0x004300d0 END
	// !DECL 0x00430400 BEGIN
	/* 430400 */ void ReleaseInnerStream();
	// !DECL 0x00430400 END
	// !DECL 0x00430420 BEGIN
	/* 430420 */ virtual void ReadBytes(void* buffer, uint size);
	// !DECL 0x00430420 END
	// !DECL 0x00430490 BEGIN
	/* 430490 */ virtual void WriteBytes(const void* buffer, uint size);
	// !DECL 0x00430490 END
	// !DECL 0x00430500 BEGIN
	/* 430500 */ virtual void Seek(longlong offset, int mode);
	// !DECL 0x00430500 END
	// !DECL 0x004305c0 BEGIN
	/* 4305C0 */ virtual void LockRegion(longlong offset, longlong size);
	// !DECL 0x004305c0 END
	// !DECL 0x00430640 BEGIN
	/* 430640 */ virtual void UnlockRegion(longlong offset, longlong size);
	// !DECL 0x00430640 END
	// !DECL 0x00430b90 BEGIN
	/* 430B90 */ virtual ~CDSFilterStream();
	// !DECL 0x00430b90 END
	// !DECL 0x00430c10 BEGIN
	/* 430C10 */ virtual void Close();
	// !DECL 0x00430c10 END
	// !DECL 0x00430ca0 BEGIN
	/* 430CA0 */ void BindSource(IDSStream* stream, longlong start, longlong end);
	// !DECL 0x00430ca0 END
	// !DECL 0x00430d00 BEGIN
	/* 430D00 */ virtual void SetSize(longlong size);
	// !DECL 0x00430d00 END
	// !DECL 0x00430dd0 BEGIN
	/* 430DD0 */ CDSFilterStream(IDSStream* stream, longlong start, longlong end);
	// !DECL 0x00430dd0 END
	// !DECL 0x00430f40 BEGIN
	/* 430F40 */ virtual CDSObject* Clone();
	// !DECL 0x00430f40 END
};

STATIC_ASSERT(sizeof(CDSFilterStream) == 0x38);

#endif
