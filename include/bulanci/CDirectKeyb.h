#ifndef _C_DIRECT_KEYB
#define _C_DIRECT_KEYB

#include "CDSObject.h"

struct IDirectInputW;
struct IDirectInputDeviceW;

class CDirectKeyb : public CDSObject {
	uchar current[256];
	uchar previous[256];
	IDirectInputW* directInput;
	IDirectInputDeviceW* device;

public:
    virtual CDSObject* GetOwner() { return this; }
	enum KeyEdge { Unchanged, Pressed, Released };

	// !DECL 0x004121d0 BEGIN
	/* 4121D0 */ CDirectKeyb();
	// !DECL 0x004121d0 END
	// !DECL 0x00412302 BEGIN
	// Catch block of the constructor.
	// !DECL 0x00412302 END
	// !DECL 0x00412340 BEGIN
	/* 412340 */ virtual ClassRegEntry* GetObjectClassTable();
	// !DECL 0x00412340 END
	// !DECL 0x00412350 BEGIN
	/* 412350 */ virtual ~CDirectKeyb();
	// !DECL 0x00412350 END
	// !DECL 0x004123d0 BEGIN
	/* 4123D0 */ static void* __cdecl CreateObject();
	// !DECL 0x004123d0 END
	// !DECL 0x00412440 BEGIN
	// Primary scalar deleting destructor.
	// !DECL 0x00412440 END

	// !DECL 0x00412160 BEGIN
	/* 412160 */ void CDirectKeyb_PollKeyboard();
	// !DECL 0x00412160 END
	// !DECL 0x004121a0 BEGIN
	/* 4121A0 */ KeyEdge CDirectKeyb_GetKeyEdge(uchar scanCode);
	// !DECL 0x004121a0 END
};
STATIC_ASSERT(sizeof(CDirectKeyb) == 0x20c);

#endif
