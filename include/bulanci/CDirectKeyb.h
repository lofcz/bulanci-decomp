#ifndef _C_DIRECT_KEYB
#define _C_DIRECT_KEYB

#include <globals.h>

// IDirectInputDevice::GetDeviceState is the tenth COM method.
struct KeyboardDevice {
	struct Methods {
		void* preceding[9];
		HRESULT (__stdcall *GetDeviceState)(KeyboardDevice*, DWORD, void*);
	} *methods;
};

class CDirectKeyb {
	void* vtable;
	uchar current[256];
	uchar previous[256];
	void* directInput;
	KeyboardDevice* device;

public:
	enum KeyEdge { Unchanged, Pressed, Released };

	// !DECL 0x00412302 BEGIN
	/* 412302 */ uchar Catch_00412302();
	// !DECL 0x00412302 END
	// !DECL 0x00412340 BEGIN
	/* 412340 */ uchar* CDirectKeyb_GetClassTable();
	// !DECL 0x00412340 END
	// !DECL 0x00412350 BEGIN
	/* 412350 */ uchar CDirectKeyb_dtor(uint*);
	// !DECL 0x00412350 END
	// !DECL 0x00412440 BEGIN
	/* 412440 */ void* CDirectKeyb_ScalarDeletingDtor(uchar flags);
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
