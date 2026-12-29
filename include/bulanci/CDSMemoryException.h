#ifndef _C_D_S_MEMORY_EXCEPTION
#define _C_D_S_MEMORY_EXCEPTION

#include "CDSException.h"

class CDSMemoryException : public CDSException {
    wchar_t fallback[20];
    uint requestedBytes;
    wchar_t message[256];

public:
	// !DECL 0x004349c0 BEGIN
	/* 4349C0 */ wchar_t* CDSMemoryException_What(const wchar_t* format);
	// !DECL 0x004349c0 END
	// !DECL 0x00434a70 BEGIN
	/* 434A70 */ CDSMemoryException* CDSMemoryException_ctor();
	// !DECL 0x00434a70 END
	// !DECL 0x00434a90 BEGIN
	/* 434A90 */ uchar* CDSMemoryException_GetClassTable();
	// !DECL 0x00434a90 END
};
STATIC_ASSERT(sizeof(CDSMemoryException) == 0x240);

#endif
