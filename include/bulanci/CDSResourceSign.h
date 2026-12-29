#ifndef _C_D_S_RESOURCE_SIGN
#define _C_D_S_RESOURCE_SIGN

#include "CDSResInfo.h"
#include "CDate.h"
#include "CDsString.h"

class CDSResourceSign : public CDSObject::VirtualBase, public IDSStreamable,
                        public IDSResource, public IDSReferenced {
    struct SignatureDate : public CDate {
        SignatureDate() { SetDate(0, 1, 1); }
    } date;
    CDsString author;
    CDsString description;
    uchar flags;

public:
    const CDate& GetDate() const { return date; }
    virtual uchar* GetInterfaceTypeInfo();
    virtual CDSObject* GetOwner();
	// !DECL 0x00434310 BEGIN
	/* 434310 */ virtual void Serialize(IDSStream* stream);
	// !DECL 0x00434310 END
	// !DECL 0x004343a0 BEGIN
	/* 4343A0 */ virtual void Deserialize(IDSStream* stream);
	// !DECL 0x004343a0 END
	// !DECL 0x00434540 BEGIN
	/* 434540 */ CDSResourceSign();
	// !DECL 0x00434540 END
	// !DECL 0x004345c0 BEGIN
	/* 4345C0 */ virtual char** GetObjectClassTable();
	// !DECL 0x004345c0 END
	// !DECL 0x004345d0 BEGIN
	// !DECL 0x004345d0 END
	// !DECL 0x004345e0 BEGIN
	// !DECL 0x004345e0 END
	// !DECL 0x004345f0 BEGIN
	// !DECL 0x004345f0 END
	// !DECL 0x00434610 BEGIN
	/* 434610 */ virtual void ReleaseObject();
	// !DECL 0x00434610 END
	// !DECL 0x00434640 BEGIN
	// !DECL 0x00434640 END
	// !DECL 0x00434650 BEGIN
	// !DECL 0x00434650 END
	// !DECL 0x00434660 BEGIN
	// !DECL 0x00434660 END
	// !DECL 0x00434670 BEGIN
	// !DECL 0x00434670 END
    // !DECL 0x00434930 BEGIN
    static void* CreateObject();
    // !DECL 0x00434930 END
	// !DECL 0x004349a0 BEGIN
	// !DECL 0x004349a0 END

	// !DECL 0x0047d1d0 BEGIN
	/* 47D1D0 */ uchar RegisterCDSResourceSignAsClass94();
	// !DECL 0x0047d1d0 END
	// !DECL 0x0047d200 BEGIN
	/* 47D200 */ uchar RegisterCDSResourceSignAuxClass1();
	// !DECL 0x0047d200 END
	// !DECL 0x0047d230 BEGIN
	/* 47D230 */ uchar RegisterCDSResourceSignAuxClass2();
	// !DECL 0x0047d230 END
	// !DECL 0x0047d260 BEGIN
	/* 47D260 */ uchar RegisterCDSResourceSignAuxClass3();
	// !DECL 0x0047d260 END
};

#endif
