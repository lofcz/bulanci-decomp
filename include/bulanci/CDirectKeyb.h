#ifndef _C_DIRECT_KEYB
#define _C_DIRECT_KEYB

#include "CDSObject.h"
#include <Guiddef.h>

struct _DIDATAFORMAT;
struct IUnknown;

// DirectInput 3 COM slots used by the keyboard.
struct IDirectInputDeviceW {
	struct Methods {
		void* unknown00[2];
		ulong (__stdcall *Release)(IDirectInputDeviceW*);
		void* unknown0c[4];
		HRESULT (__stdcall *Acquire)(IDirectInputDeviceW*);
		HRESULT (__stdcall *Unacquire)(IDirectInputDeviceW*);
		HRESULT (__stdcall *GetDeviceState)(IDirectInputDeviceW*, DWORD, void*);
		void* getDeviceData;
		HRESULT (__stdcall *SetDataFormat)(IDirectInputDeviceW*, const _DIDATAFORMAT*);
		void* setEventNotification;
		HRESULT (__stdcall *SetCooperativeLevel)(IDirectInputDeviceW*, HWND, DWORD);
	} *methods;
};

struct IDirectInputW {
	struct Methods {
		void* unknown00[2];
		ulong (__stdcall *Release)(IDirectInputW*);
		HRESULT (__stdcall *CreateDevice)(IDirectInputW*, const GUID&, IDirectInputDeviceW**, IUnknown*);
	} *methods;
};

class CDirectKeyb : public CDSObject::VirtualBase {
	uchar current[256];
	uchar previous[256];
	IDirectInputW* directInput;
	IDirectInputDeviceW* device;

public:
	enum KeyEdge { Unchanged, Pressed, Released };
	virtual void ReleaseObject();

	// !DECL 0x004121d0 BEGIN
	/* 4121D0 */ CDirectKeyb();
	// !DECL 0x004121d0 END
	// !DECL 0x00412302 BEGIN
	// Catch block of the constructor.
	// !DECL 0x00412302 END
	// !DECL 0x00412340 BEGIN
	/* 412340 */ virtual char** GetObjectClassTable();
	// !DECL 0x00412340 END
	// !DECL 0x00412350 BEGIN
	/* 412350 */ virtual ~CDirectKeyb();
	// !DECL 0x00412350 END
	// !DECL 0x004123d0 BEGIN
	/* 4123D0 */ static CDirectKeyb* CreateObject();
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
