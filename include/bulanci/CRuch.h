#ifndef _C_RUCH
#define _C_RUCH

#include "CDSView.h"
#include "CDSUpdatedItem.h"

class CRuch : public CDSView {
public:
	// !DECL 0x00423c20 BEGIN
	/* 423C20 */ void* CRuch_ctor(void* param_1);
	// !DECL 0x00423c20 END
	// !DECL 0x00423d00 BEGIN
	/* 423D00 */ uchar* CRuch_GetClassTable();
	// !DECL 0x00423d00 END
	// !DECL 0x00423d10 BEGIN
	/* 423D10 */ void CRuch_dtor(uchar param_1);
	// !DECL 0x00423d10 END
	// !DECL 0x00423d70 BEGIN
	/* 423D70 */ uchar CRuch_ScalarDeletingDtor_thunk_Sub18(uchar param_1);
	// !DECL 0x00423d70 END
	// !DECL 0x00423d80 BEGIN
	/* 423D80 */ uchar CRuch_ScalarDeletingDtor_thunk_Sub4(uchar param_1);
	// !DECL 0x00423d80 END
	// !DECL 0x00423d90 BEGIN
	/* 423D90 */ uchar CRuch_ScalarDeletingDtor_thunk_Sub68(uchar param_1);
	// !DECL 0x00423d90 END
	// !DECL 0x00423da0 BEGIN
	/* 423DA0 */ uchar CRuch_ScalarDeletingDtor_thunk_Sub10(uchar param_1);
	// !DECL 0x00423da0 END
	// !DECL 0x00423dc0 BEGIN
	/* 423DC0 */ void* CRuch_ScalarDeletingDtor(uchar param_1);
	// !DECL 0x00423dc0 END
	// !DECL 0x00423de0 BEGIN
	// The scheduler calls the secondary interface directly after the view.
	class Timer : public IDSUpdated {
		CRuch* Owner() {
			return reinterpret_cast<CRuch*>(reinterpret_cast<char*>(this) - sizeof(CDSView));
		}
	public:
		virtual void OnTimer(uint index);
	};
	// !DECL 0x00423de0 END
	// !DECL 0x00423e60 BEGIN
	/* 423E60 */ void CRuch_Render_DrawVerticalLine(uchar param_1);
	// !DECL 0x00423e60 END
};

#endif
