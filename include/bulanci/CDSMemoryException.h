#ifndef _C_D_S_MEMORY_EXCEPTION
#define _C_D_S_MEMORY_EXCEPTION

#include "CDSException.h"

class CDSMemoryException : public CDSException {
    static CDSMemoryException instance;
    uint requestedBytes;
    wchar_t message[256];

public:
	// !DECL 0x004349c0 BEGIN
	/* 4349C0 */ wchar_t* CDSMemoryException_What(const wchar_t* format);
	// !DECL 0x004349c0 END
    // !DECL 0x004349e0 BEGIN
    static void ThrowBadAlloc(uint bytes);
    // !DECL 0x004349e0 END
	// !DECL 0x00434a70 BEGIN
	/* 434A70 */ CDSMemoryException();
	// !DECL 0x00434a70 END
	// !DECL 0x00434a90 BEGIN
	/* 434A90 */ uchar* CDSMemoryException_GetClassTable();
	// !DECL 0x00434a90 END
};
STATIC_ASSERT(sizeof(CDSMemoryException) == 0x240);

#endif
