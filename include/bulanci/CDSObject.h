#ifndef _C_D_S_OBJECT
#define _C_D_S_OBJECT

#include <globals.h>

class IDSInterface;

// A concrete registered class without interface links supplies GetOwner()
// itself. Its slot follows the inherited methods, including FormatMessage
// on exceptions. The common base has only the three slots below.
class CDSObject {
public:
	// !DECL 0x004011e0 BEGIN
	/* 4011E0 */ virtual ClassRegEntry* GetObjectClassTable();
	// !DECL 0x004011e0 END
	// !DECL 0x00403510 BEGIN
	/* 403510 */ virtual ~CDSObject() {}
	// !DECL 0x00403510 END
	// !DECL 0x004245c0 BEGIN
	/* 4245C0 */ virtual void ReleaseObject();
	// !DECL 0x004245c0 END
	// !DECL 0x0042e9a0 BEGIN
	/* 42E9A0 */ IDSInterface* TryCast(uint interfaceId);
	// !DECL 0x0042e9a0 END
	// !DECL 0x0042e9f0 BEGIN
	/* 42E9F0 */ IDSInterface* CheckedCast(uint interfaceId);
	// !DECL 0x0042e9f0 END
};

#endif
