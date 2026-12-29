#pragma once

#include "CWindow.h"
#include "CDynPtrArray.h"
#include "CHelpScript.h"
#include "PageNavigation.h"

class CHelpDlg : public CWindow {
    CDynPtrArray pages;
    int pageIndex;
    CHelpView* pageView;
    CDSStreamReference<CHelpScript> script;
    CIcon* navigation[PageNavigation::ButtonCount];
public:
    enum { ClassId = 0x818 };

    static void* __cdecl CreateObject();
    void LoadHelpPage(int index);
    virtual void CDSApp_RouteSyntheticCloseEvent(ushort message, uint first, uint second);
    CHelpDlg();
    virtual ClassRegEntry* GetObjectClassTable();
    virtual ~CHelpDlg();
};
STATIC_ASSERT(sizeof(CHelpDlg) == 0x9c);
