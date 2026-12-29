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
    DS_DECLARE_CLASS(CHelpDlg);

    void LoadHelpPage(int index);
    virtual void OnCommand(ushort message, uint first, uint second);
    CHelpDlg();
    virtual ~CHelpDlg();
};
C_ASSERT(sizeof(CHelpDlg) == 0x9c);
