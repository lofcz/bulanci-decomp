#ifndef BULANCI_C_HELP_DLG_H
#define BULANCI_C_HELP_DLG_H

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

    // !DECL 0x00422280 BEGIN
    static void* __cdecl CreateObject();
    // !DECL 0x00422280 END
    // !DECL 0x00421c10 BEGIN
    void LoadHelpPage(int index);
    // !DECL 0x00421c10 END
    // !DECL 0x00421dd0 BEGIN
    virtual void CDSApp_RouteSyntheticCloseEvent(ushort message, uint first, uint second);
    // !DECL 0x00421dd0 END
    // !DECL 0x00421e40 BEGIN
    CHelpDlg();
    // !DECL 0x00421e40 END
    // !DECL 0x004220a0 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x004220a0 END
    // !DECL 0x004220b0 BEGIN
    // !DECL 0x004220b0 END
    // !DECL 0x004220c0 BEGIN
    // !DECL 0x004220c0 END
    // !DECL 0x004220d0 BEGIN
    // !DECL 0x004220d0 END
    // !DECL 0x004220e0 BEGIN
    virtual ~CHelpDlg();
    // !DECL 0x004220e0 END
    // !DECL 0x004222f0 BEGIN
    // !DECL 0x004222f0 END
};
STATIC_ASSERT(sizeof(CHelpDlg) == 0x9c);

#endif
