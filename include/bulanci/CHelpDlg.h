#pragma once

#include "CWindow.h"
#include "CHelpScript.h"
#include "PageNavigation.h"

class CHelpView;

class CHelpDlg : public CWindow {
    PageNavigation::PageList<CHelpScript> pages;
    int pageIndex;
    CHelpView* pageView;
    CDSReference<CHelpScript> script;
    PageNavigation::Buttons navigation;
public:
    enum { ClassId = 0x818 };
    static ClassRegEntry classInfo;

    static void* __cdecl CreateObject();
    void LoadHelpPage(int index);
    virtual void OnCommand(ushort message, uint first, uint second);
    CHelpDlg();
    virtual ClassRegEntry* GetObjectClassTable();
    virtual ~CHelpDlg();
};
STATIC_ASSERT(sizeof(CHelpDlg) == 0x9c);
