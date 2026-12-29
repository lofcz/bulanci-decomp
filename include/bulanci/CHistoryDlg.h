#pragma once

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

    void LoadHistoryPage(int index);
    virtual void CDSApp_RouteSyntheticCloseEvent(ushort message, uint first, uint second);
    CHistoryDlg();
    virtual ClassRegEntry* GetObjectClassTable();
    virtual ~CHistoryDlg();
    static void* __cdecl CreateObject();
};
STATIC_ASSERT(sizeof(CHistoryDlg) == 0x9c);
