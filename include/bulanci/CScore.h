#ifndef _C_SCORE
#define _C_SCORE

#include "CWindow.h"

class CScore : public CWindow {
public:
	// !DECL 0x0040abe0 BEGIN
	/* 40ABE0 */ virtual bool OnKeyDown(uchar key, bool repeat);
	// !DECL 0x0040abe0 END
	// !DECL 0x0040bdd0 BEGIN
	/* 40BDD0 */ uchar* GetClassIdentifier();
	// !DECL 0x0040bdd0 END
	// !DECL 0x0040bde0 BEGIN
	/* 40BDE0 */ uchar CScore_ScalarDeletingDtor_thunk_n0x18(uchar param_1);
	// !DECL 0x0040bde0 END
	// !DECL 0x0040bdf0 BEGIN
	/* 40BDF0 */ uchar CScore_ScalarDeletingDtor_thunk_n0x4(uchar param_1);
	// !DECL 0x0040bdf0 END
	// !DECL 0x0040be00 BEGIN
	/* 40BE00 */ uchar CScore_ScalarDeletingDtor_thunk_n0x10(uchar param_1);
	// !DECL 0x0040be00 END
	// !DECL 0x0040e120 BEGIN
	/* 40E120 */ void CScore_dtor();
	// !DECL 0x0040e120 END
	// !DECL 0x0040efd0 BEGIN
	/* 40EFD0 */ uint* Create();
	// !DECL 0x0040efd0 END
	// !DECL 0x0040f070 BEGIN
	/* 40F070 */ void* CScore_ScalarDeletingDtor(uchar param_1);
	// !DECL 0x0040f070 END

	// !DECL 0x00411010 BEGIN
	/* 411010 */ uchar CScore_ctor(uchar param_1);
	// !DECL 0x00411010 END
};

#endif
