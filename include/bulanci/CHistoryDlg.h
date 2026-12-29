#ifndef BULANCI_C_HISTORY_DLG_H
#define BULANCI_C_HISTORY_DLG_H

#include "CWindow.h"
#include "CDynPtrArray.h"
#include "CHistoryScript.h"
#include "PageNavigation.h"

class CHistoryDlg : public CWindow {
    CDynPtrArray pages;
    int pageIndex;
    CHistoryView* pageView;
    CDSStreamReference<CHistoryScript> script;
    CIcon* navigation[PageNavigation::ButtonCount];

public:
    enum { ClassId = 0x803 };


    int PageIndex() const { return pageIndex; }

    // !DECL 0x00422f70 BEGIN
    void LoadHistoryPage(int index);
    // !DECL 0x00422f70 END
    // !DECL 0x00423130 BEGIN
    virtual void CDSApp_RouteSyntheticCloseEvent(ushort message, uint first, uint second);
    // !DECL 0x00423130 END
    // !DECL 0x004231d0 BEGIN
    CHistoryDlg();
    // !DECL 0x004231d0 END
    // !DECL 0x00423430 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x00423430 END
    // !DECL 0x00423440 BEGIN
    // !DECL 0x00423440 END
    // !DECL 0x00423450 BEGIN
    // !DECL 0x00423450 END
    // !DECL 0x00423460 BEGIN
    // !DECL 0x00423460 END
    // !DECL 0x00423470 BEGIN
    virtual ~CHistoryDlg();
    // !DECL 0x00423470 END
    // !DECL 0x00423680 BEGIN
    // !DECL 0x00423680 END
    // !DECL 0x00423610 BEGIN
    static void* __cdecl CreateObject();
    // !DECL 0x00423610 END
};
STATIC_ASSERT(sizeof(CHistoryDlg) == 0x9c);

#endif
