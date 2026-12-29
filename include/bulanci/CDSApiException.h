#ifndef _C_D_S_API_EXCEPTION
#define _C_D_S_API_EXCEPTION

#include "CDSException.h"
#include "CDsString.h"

class CDSApiException : public CDSException {
	CDsString message;
	DWORD error;
public:
	// !DECL 0x00434b00 BEGIN
	/* 434B00 */ uchar* CDSApiException_GetClassTable();
	// !DECL 0x00434b00 END
	// !DECL 0x00434b20 BEGIN
	/* 434B20 */ ~CDSApiException();
	// !DECL 0x00434b20 END
	// !DECL 0x00434c70 BEGIN
	/* 434C70 */ wchar_t* CDSApiException_What(const wchar_t* format);
	// !DECL 0x00434c70 END
	// !DECL 0x00434d00 BEGIN
	/* 434D00 */ static void CDSApiException_ThrowFromGetLastError();
	// !DECL 0x00434d00 END
	// !DECL 0x00434d50 BEGIN
	/* 434D50 */ static void CDSApiException_ThrowFromWin32(uint code);
	// !DECL 0x00434d50 END
	// !DECL 0x00434e10 BEGIN
	/* 434E10 */ void* CDSApiException_DtorScalar(uint flags);
	// !DECL 0x00434e10 END
};

STATIC_ASSERT(sizeof(CDSApiException) == 0x44);

#endif
