#ifndef _C_D_S_OBJECT
#define _C_D_S_OBJECT

#include <globals.h>

class CDSObject {
public:
	// Streams combine several virtual interfaces with this primary base.
	class VirtualBase {
	public:
		virtual char** GetObjectClassTable() = 0;
		virtual ~VirtualBase() = 0;
		virtual void ReleaseObject() = 0;
	};

	struct Vtable {
		char** (__thiscall *getClassTable)(CDSObject*);
		void* (__thiscall *destroy)(CDSObject*, uint flags);
		void (__thiscall *release)(CDSObject*);
	};
	const Vtable* objectVtable;

	// !DECL 0x004011e0 BEGIN
	/* 4011E0 */ char** CDSObject_GetClassTable();
	// !DECL 0x004011e0 END
	// !DECL 0x00403510 BEGIN
	/* 403510 */ void ResetObjectVtable();
	// !DECL 0x00403510 END
	// !DECL 0x00414a80 BEGIN
	/* 414A80 */ CGame* CGame_ctor(CGame* param_1);
	// !DECL 0x00414a80 END
	// !DECL 0x004245c0 BEGIN
	/* 4245C0 */ void CDSObject_ReleaseViaVtable();
	// !DECL 0x004245c0 END
	// !DECL 0x00425620 BEGIN
	/* 425620 */ void* CDSObject_CtorWithImage(int* param_1, int param_2, char param_3);
	// !DECL 0x00425620 END
	// !DECL 0x004256c0 BEGIN
	/* 4256C0 */ void CDSObject_dtor(uchar param_1);
	// !DECL 0x004256c0 END
	// !DECL 0x0043b060 BEGIN
	/* 43B060 */ uchar CDSDirectPlaySender_ctor(uchar param_1);
	// !DECL 0x0043b060 END
	// !DECL 0x0043c7c0 BEGIN
	/* 43C7C0 */ uint* CDSDirectSound_ctor(uchar param_1);
	// !DECL 0x0043c7c0 END
	// !DECL 0x00447170 BEGIN
	/* 447170 */ void* CDSWorkingThread_InitState();
	// !DECL 0x00447170 END
	// !DECL 0x004471d0 BEGIN
	/* 4471D0 */ uchar CDSWorkingThread_Start(char param_1);
	// !DECL 0x004471d0 END
};

extern "C" const CDSObject::Vtable CDSObject_vftable;

#endif
