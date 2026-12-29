#ifndef _C_D_S_CHAINED
#define _C_D_S_CHAINED

#include <globals.h>
#include "CDSObject.h"

class CDSChained : public CDSObject {
	friend class CDSChain;
protected:
	const void* const* streamableVtable;
	CDSChained* previous;
	CDSChained* next;

public:
	// !DECL 0x004032c0 BEGIN
	/* 4032C0 */ uchar* CDSChained_GetTypeInfo();
	// !DECL 0x004032c0 END
	// !DECL 0x004032d0 BEGIN
	/* 4032D0 */ uint* CDSChained_ctor(uint* param_1);
	// !DECL 0x004032d0 END
	// !DECL 0x0040b560 BEGIN
	/* 40B560 */ void* CDSChained_InitWithRect(int* param_1);
	// !DECL 0x0040b560 END
	// !DECL 0x0042f8a0 BEGIN
	/* 42F8A0 */ void ResetBaseVtables();
	// !DECL 0x0042f8a0 END
	// !DECL 0x00433dc0 BEGIN
	/* 433DC0 */ uchar CDSChained_ScalarDeletingDtor_thunk(uchar param_1);
	// !DECL 0x00433dc0 END
	// !DECL 0x00433dd0 BEGIN
	/* 433DD0 */ void* CDSChained_ScalarDeletingDtor(uchar param_1);
	// !DECL 0x00433dd0 END

	// !DECL 0x0042f820 BEGIN
	/* 42F820 */ void InsertAfter(CDSChained* anchor);
	// !DECL 0x0042f820 END
	// !DECL 0x0042f780 BEGIN
	/* 42F780 */ void Link(CDSChained*& leftNext, CDSChained*& rightPrevious);
	// !DECL 0x0042f780 END
	// !DECL 0x0042f7a0 BEGIN
	/* 42F7A0 */ void Unlink();
	// !DECL 0x0042f7a0 END
	// !DECL 0x0042f850 BEGIN
	/* 42F850 */ void InsertBefore(CDSChained* anchor);
	// !DECL 0x0042f850 END
	// !DECL 0x0042f880 BEGIN
	/* 42F880 */ void MoveAfter(CDSChained* anchor);
	// !DECL 0x0042f880 END
	// !DECL 0x0042f890 BEGIN
	/* 42F890 */ void MoveBefore(CDSChained* anchor);
	// !DECL 0x0042f890 END
};

#endif
