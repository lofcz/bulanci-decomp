#ifndef _C_D_S_OBJECT
#define _C_D_S_OBJECT

#include <globals.h>

class CDSObject {
public:
	// !DECL 0x004011e0 BEGIN
	/* 4011E0 */ virtual char** GetObjectClassTable();
	// !DECL 0x004011e0 END
	// !DECL 0x00403510 BEGIN
	/* 403510 */ virtual ~CDSObject() {}
	// !DECL 0x00403510 END
	// !DECL 0x004245c0 BEGIN
	/* 4245C0 */ virtual void ReleaseObject();
	// !DECL 0x004245c0 END
};

#endif
