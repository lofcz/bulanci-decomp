#ifndef _C_D_S_MEMORY_EXCEPTION
#define _C_D_S_MEMORY_EXCEPTION

#include "CDSException.h"

class CDSMemoryException : public CDSException {
    // !DECL 0x0047d290 BEGIN
    static CDSMemoryException instance;
    // !DECL 0x0047d290 END
    // !DECL 0x0047ea50 BEGIN
    // VC8 registers the destructor of instance at startup.
    // !DECL 0x0047ea50 END
    uint requestedBytes;
    wchar_t message[256];

public:
    virtual CDSObject* GetOwner() { return this; }
    // !DECL 0x00434aa0 BEGIN
    static void* __cdecl CreateObject();
    // !DECL 0x00434aa0 END
	// !DECL 0x004349c0 BEGIN
	/* 4349C0 */ virtual const wchar_t* FormatMessage(const wchar_t* format);
	// !DECL 0x004349c0 END
    // !DECL 0x004349e0 BEGIN
    static void ThrowBadAlloc(uint bytes);
    // !DECL 0x004349e0 END
	// !DECL 0x00434a70 BEGIN
	/* 434A70 */ CDSMemoryException() throw();
	// !DECL 0x00434a70 END
	// !DECL 0x00434a90 BEGIN
	/* 434A90 */ virtual ClassRegEntry* GetObjectClassTable();
	// !DECL 0x00434a90 END
};
STATIC_ASSERT(sizeof(CDSMemoryException) == 0x240);

#endif
