#ifndef _C_D_S_BACK_BUFFER
#define _C_D_S_BACK_BUFFER

#include <globals.h>
#include "CDSObject.h"
#include "CDSImage.h"

struct DrawSurface {
	struct Vtable {
		const void* methods[27];
		HRESULT (__stdcall *Restore)(DrawSurface*);
	};
	const Vtable* vtable;
};

class CDSBackBuffer : public CDSObject::VirtualBase, public CDSImage::Raster {
private:
	DrawSurface* surface;
public:
	virtual CDSObject* GetOwner();
	virtual void ReleaseObject();
	// !DECL 0x004298b0 BEGIN
	/* 4298B0 */ uchar RestoreSurface();
	// !DECL 0x004298b0 END
	// !DECL 0x0042ad20 BEGIN
	/* 42AD20 */ virtual char** GetObjectClassTable();
	// !DECL 0x0042ad20 END
	// !DECL 0x0042ad30 BEGIN
	/* 42AD30 */ uchar CDSBackBuffer_OnEvent(uchar param_1);
	// !DECL 0x0042ad30 END
	// !DECL 0x0042adb0 BEGIN
	/* 42ADB0 */ void* CDSBackBuffer_DtorScalar(uchar param_1);
	// !DECL 0x0042adb0 END

	// !DECL 0x0042ad40 BEGIN
	/* 42AD40 */ void CDSBackBuffer_dtor(void* param_1);
	// !DECL 0x0042ad40 END
};

#endif
