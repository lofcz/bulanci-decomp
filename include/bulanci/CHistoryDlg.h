#pragma once

#include "CWindow.h"
#include "CHistoryScript.h"
#include "PageNavigation.h"

class CHistoryDlg : public CWindow {
    PageNavigation::PageList<CHistoryScript> pages;
    int pageIndex;
    CHistoryView* pageView;
    CDSReference<CHistoryScript> script;
    CIcon* navigation[PageNavigation::ButtonCount];
public:
    enum { ClassId = 0x803 };
    static ClassRegEntry classInfo;

    int PageIndex() const { return pageIndex; }

    void LoadHistoryPage(int index);
    virtual void OnCommand(ushort message, uint first, uint second);
    CHistoryDlg();
    virtual ClassRegEntry* GetObjectClassTable();
    virtual ~CHistoryDlg();
    static void* __cdecl CreateObject();
};
STATIC_ASSERT(sizeof(CHistoryDlg) == 0x9c);
