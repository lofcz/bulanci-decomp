#ifndef _C_WINDOW
#define _C_WINDOW

#include "CDSView.h"

class CWindow : public CDSView {
protected:
	bool fillBackground;
	CDSObject* resource;
public:
	CWindow() {
		extern const CDSObject::Vtable CWindow_vftable;
		extern const void* const CWindow_streamable_vftable[];
		extern const IDSEventHandler::EventVtable CWindow_event_vftable;
		extern const void* const CWindow_userData_vftable[];
		objectVtable = &CWindow_vftable;
		streamableVtable = CWindow_streamable_vftable;
		eventVtable = &CWindow_event_vftable;
		userDataVtable = CWindow_userData_vftable;
		resource = 0;
	}
	// !DECL 0x00401910 BEGIN
	~CWindow();
	// !DECL 0x00401910 END
	CWindow(uint param_1, uint param_2, uint param_3, uint param_4, uchar param_5) {
		CWindow_BuildAt(param_1, param_2, param_3, param_4, param_5);
	}

	// !DECL 0x00403d60 BEGIN
	/* 403D60 */ uint CWindow_OnKeyDownTabEscEnter(char param_1, char param_2);
	// !DECL 0x00403d60 END
	// !DECL 0x004049b0 BEGIN
	/* 4049B0 */ uchar* CWindow_GetTypeDescriptor();
	// !DECL 0x004049b0 END
	// !DECL 0x00405560 BEGIN
	/* 405560 */ uchar CWindow_BuildAt(int param_1, int param_2, int param_3, int param_4, uchar param_5);
	// !DECL 0x00405560 END
	// !DECL 0x004055c0 BEGIN
	/* 4055C0 */ void CWindow_Render(uchar param_1);
	// !DECL 0x004055c0 END
	// !DECL 0x004064e0 BEGIN
	/* 4064E0 */ static CWindow* Create();
	// !DECL 0x004064e0 END
	// !DECL 0x0040baa0 BEGIN
	/* 40BAA0 */ uchar CWindow_ctor(uchar param_1);
	// !DECL 0x0040baa0 END
	// !DECL 0x0040bc10 BEGIN
	/* 40BC10 */ uchar CWindow_ScalarDeletingDtor_thunk_Sub18(uchar param_1);
	// !DECL 0x0040bc10 END
	// !DECL 0x0040be20 BEGIN
	/* 40BE20 */ uchar CWindow_ScalarDeletingDtor_thunk(uchar param_1);
	// !DECL 0x0040be20 END
	// !DECL 0x0040c540 BEGIN
	/* 40C540 */ uchar CWindow_ScalarDeletingDtor_thunk_0040c540(uchar param_1);
	// !DECL 0x0040c540 END
	// !DECL 0x0040f120 BEGIN
	/* 40F120 */ void* ScalarDeletingDtor(uint flags);
	// !DECL 0x0040f120 END
	// !DECL 0x0042c660 BEGIN
	/* 42C660 */ uint CWindow_FindNextFocusable(char param_1);
	// !DECL 0x0042c660 END
	// !DECL 0x0042ccd0 BEGIN
	/* 42CCD0 */ uchar CWindow_FocusSibling(char param_1);
	// !DECL 0x0042ccd0 END
};

STATIC_ASSERT(sizeof(CWindow) == 0x70);

#endif
