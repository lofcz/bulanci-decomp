#ifndef _C_HISTORY_DLG
#define _C_HISTORY_DLG

#include "CWindow.h"
#include "CDynPtrArray.h"
#include "CHistoryScript.h"

class CHistoryDlg : public CWindow {
    struct Pages : CDynPtrArray {
        Pages() { size = 0; growth = 8; }
        void*& operator[](int index) { return entries[index]; }
        ~Pages() {
            size = 0;
        }
    };
    struct PageRef {
        CHistoryScript* page;
        PageRef() : page(0) {}
        void Release() {
            if (page)
                page->ReleaseObject();
        }
        CHistoryScript* operator->() const { return page; }
        PageRef& operator=(CHistoryScript* next) {
            Release();
            page = next;
            return *this;
        }
        ~PageRef() { Release(); }
    };
    Pages pages;
    int pageIndex;
    CDSView* pageView;
    PageRef currentPage;
    CIcon* icons[4];
public:
    // Inlined in CMenu at 0x00423a51.
    int PageIndex() const { return pageIndex; }

	// !DECL 0x00422f70 BEGIN
	/* 422F70 */ void LoadHistoryPage(int index);
	// !DECL 0x00422f70 END
	// !DECL 0x00423130 BEGIN
	/* 423130 */ virtual void CDSApp_RouteSyntheticCloseEvent(ushort message, uint first, uint second);
	// !DECL 0x00423130 END
	// !DECL 0x004231d0 BEGIN
	/* 4231D0 */ CHistoryDlg();
	// !DECL 0x004231d0 END
	// !DECL 0x00423430 BEGIN
	/* 423430 */ virtual ClassRegEntry* GetObjectClassTable();
	// !DECL 0x00423430 END
	// !DECL 0x00423440 BEGIN
	// !DECL 0x00423440 END
	// !DECL 0x00423450 BEGIN
	// !DECL 0x00423450 END
	// !DECL 0x00423460 BEGIN
	// !DECL 0x00423460 END
	// !DECL 0x00423470 BEGIN
	/* 423470 */ virtual ~CHistoryDlg();
	// !DECL 0x00423470 END
	// !DECL 0x00423680 BEGIN
	// !DECL 0x00423680 END
	// !DECL 0x00423610 BEGIN
	static void* __cdecl CreateObject();
	// !DECL 0x00423610 END
};
STATIC_ASSERT(sizeof(CHistoryDlg) == 0x9c);

#endif
