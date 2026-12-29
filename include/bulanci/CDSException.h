#ifndef _C_D_S_EXCEPTION
#define _C_D_S_EXCEPTION

#include "CDSObject.h"

class CDSException : public CDSObject {
	uchar autoDelete;
	wchar_t* cachedMessage;
	uint errorCode;
	uint messageIndex;
	wchar_t fallbackMessage[20];
	struct ExceptionVtable : CDSObject::Vtable {
		wchar_t* (__thiscall *formatMessage)(CDSException*, const wchar_t*);
	};

protected:
	explicit CDSException(const Vtable& type) {
		Initialize();
		objectVtable = &type;
	}
	CDSException(const Vtable& type, uint code, uint index, uchar release) {
		Initialize(code, index, release);
		objectVtable = &type;
	}

public:
	// !DECL 0x00434a10 BEGIN
	/* 434A10 */ CDSException* Initialize();
	// !DECL 0x00434a10 END
	// !DECL 0x00434a40 BEGIN
	/* 434A40 */ CDSException* Initialize(uint code, uint index, uchar release);
	// !DECL 0x00434a40 END

	CDSException() { Initialize(); }
	CDSException(uint code, uint index, uchar release) { Initialize(code, index, release); }
	~CDSException() { objectVtable = &CDSObject_vftable; }
	uint GetErrorCode() const { return errorCode; }
	// !DECL 0x0042fff0 BEGIN
	/* 42FFF0 */ void CDSException_ReleaseViaFlag();
	// !DECL 0x0042fff0 END
	// !DECL 0x00434a30 BEGIN
	/* 434A30 */ uchar* CDSException_GetTypeInfo();
	// !DECL 0x00434a30 END
	// !DECL 0x00434ae0 BEGIN
	/* 434AE0 */ void* CDSException_DtorScalar(uchar flags);
	// !DECL 0x00434ae0 END
	// !DECL 0x00434b80 BEGIN
	/* 434B80 */ wchar_t* CDSException_GetMessageW();
	// !DECL 0x00434b80 END
	// !DECL 0x00448a6d BEGIN
	/* 448A6D */ uchar _purecall();
	// !DECL 0x00448a6d END
	// !DECL 0x0044d39d BEGIN
	/* 44D39D */ static uint _set_abort_behavior(uint param_1, uint param_2);
	// !DECL 0x0044d39d END
};

STATIC_ASSERT(sizeof(CDSException) == 0x3c);

#endif
