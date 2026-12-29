#ifndef _C_D_S_SAFE_STREAM
#define _C_D_S_SAFE_STREAM

#include <globals.h>
#include "CDSFilterStream.h"
#include "CDSChain.h"

class CDSSafeStream : public CDSObject::VirtualBase, public IDSStream,
                      public IDSReferenced, public IDSClonable {
	CDSChain threadSlices;
	CRITICAL_SECTION criticalSection;
	CDsString name;
public:
	// !DECL 0x00433ab0 BEGIN
	/* 433AB0 */ void* CDSSafeStream_ctor(int* param_1);
	// !DECL 0x00433ab0 END
	// !DECL 0x00433b60 BEGIN
	/* 433B60 */ uchar* CDSSafeStream_GetTypeInfo();
	// !DECL 0x00433b60 END
	// !DECL 0x00433b70 BEGIN
	/* 433B70 */ virtual void Close();
	// !DECL 0x00433b70 END
	// !DECL 0x00433b90 BEGIN
	/* 433B90 */ uchar CDSSafeStream_ScalarDeletingDtor(uchar param_1);
	// !DECL 0x00433b90 END
	// !DECL 0x00433ba0 BEGIN
	/* 433BA0 */ uchar CDSSafeStream_ScalarDeletingDtor_thunk_Sub0c(uchar param_1);
	// !DECL 0x00433ba0 END
	// !DECL 0x00433bb0 BEGIN
	/* 433BB0 */ uchar CDSSafeStream_ScalarDeletingDtor_thunk_Sub14(uchar param_1);
	// !DECL 0x00433bb0 END
	// !DECL 0x00433bc0 BEGIN
	/* 433BC0 */ void CDSSafeStream_dtor(uchar param_1);
	// !DECL 0x00433bc0 END
	// !DECL 0x00433c90 BEGIN
	/* 433C90 */ void* CDSSafeStream_ScalarDeletingDtor_00433c90(uchar param_1);
	// !DECL 0x00433c90 END
	// !DECL 0x00433d70 BEGIN
	/* 433D70 */ uchar CDSSafeStream_ReleaseViaChained(int param_1);
	// !DECL 0x00433d70 END
	// !DECL 0x00446c00 BEGIN
	/* 446C00 */ virtual void WriteBytes(const void* buffer, uint size);
	// !DECL 0x00446c00 END
	// !DECL 0x00446c10 BEGIN
	/* 446C10 */ virtual void Flush();
	// !DECL 0x00446c10 END
	// !DECL 0x00446c20 BEGIN
	/* 446C20 */ virtual void SetSize(longlong size);
	// !DECL 0x00446c20 END
	// !DECL 0x00446c30 BEGIN
	/* 446C30 */ void ClearThreadSlices();
	// !DECL 0x00446c30 END
	// !DECL 0x00446ca0 BEGIN
	/* 446CA0 */ virtual CDSObject* Clone();
	// !DECL 0x00446ca0 END
	// !DECL 0x00446d30 BEGIN
	/* 446D30 */ uint* CDSSafeStream_InitBase(uchar param_1);
	// !DECL 0x00446d30 END
	// !DECL 0x00446d90 BEGIN
	/* 446D90 */ IDSStream* GetThreadSlice();
	// !DECL 0x00446d90 END
	// !DECL 0x00446f90 BEGIN
	/* 446F90 */ virtual void ReadBytes(void* buffer, uint size);
	// !DECL 0x00446f90 END
	// !DECL 0x00446fb0 BEGIN
	/* 446FB0 */ virtual void Seek(longlong offset, int origin);
	// !DECL 0x00446fb0 END
	// !DECL 0x00446fe0 BEGIN
	/* 446FE0 */ virtual longlong TellPosition();
	// !DECL 0x00446fe0 END
	// !DECL 0x00447000 BEGIN
	/* 447000 */ virtual longlong GetSize();
	// !DECL 0x00447000 END
	// !DECL 0x00447020 BEGIN
	/* 447020 */ virtual CDsString GetStreamName();
	// !DECL 0x00447020 END
};

#endif
