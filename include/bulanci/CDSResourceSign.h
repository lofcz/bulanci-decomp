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
    virtual char** GetObjectClassTable();
    virtual uchar* GetInterfaceTypeInfo();
    virtual CDSObject* GetOwner();
    virtual void Release();
    virtual void Deserialize(IDSStream* stream);
    virtual void Serialize(IDSStream* stream);
	// !DECL 0x0042e680 BEGIN
	/* 42E680 */ uchar CDSResourceSign_ReadDateField(int* param_1);
	// !DECL 0x0042e680 END
	// !DECL 0x0042e6a0 BEGIN
	/* 42E6A0 */ uchar CDSResourceSign_WriteDateField(int* param_1);
	// !DECL 0x0042e6a0 END
	// !DECL 0x00434310 BEGIN
	/* 434310 */ uchar CDSResourceSign_WriteToStream(int* param_1);
	// !DECL 0x00434310 END
	// !DECL 0x004343a0 BEGIN
	/* 4343A0 */ void CDSResourceSign_ReadFromStream(int* stream);
	// !DECL 0x004343a0 END
	// !DECL 0x00434540 BEGIN
	/* 434540 */ CDSResourceSign();
	// !DECL 0x00434540 END
	// !DECL 0x004345c0 BEGIN
	/* 4345C0 */ uchar* CDSResourceSign_GetClassData();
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
	/* 434640 */ uchar CDSResourceSign_Release_thunk_n0x4(int param_1);
	// !DECL 0x00434640 END
	// !DECL 0x00434650 BEGIN
	/* 434650 */ uchar CDSResourceSign_Release_thunk_n0x8(int param_1);
	// !DECL 0x00434650 END
	// !DECL 0x00434660 BEGIN
	/* 434660 */ uchar CDSResourceSign_Release_thunk_n0x10(int param_1);
	// !DECL 0x00434660 END
	// !DECL 0x00434670 BEGIN
	// !DECL 0x00434670 END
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
