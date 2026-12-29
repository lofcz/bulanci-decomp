#ifndef BULANCI_CPAUSEDLG_H
#define BULANCI_CPAUSEDLG_H

#include "CWindow.h"

class CPauseDlg : public CWindow {
    enum { DialogWidth = 306, DialogHeight = 90, ChatHeight = 200 };
    enum { PauseOptions = CenterHorizontally | CenterVertically | 0x20 };

    CGame* game;
    CButton* pauseButton;
    CButton* resumeButton;

    // !DECL 0x0040ac50 BEGIN
    void ShowSetup();
    // !DECL 0x0040ac50 END

public:
    enum { ClassId = 0x808 };

    CPauseDlg() {}

    // !DECL 0x0040ac20 BEGIN
    virtual bool CDSView_OnKeyDown(uchar key, bool systemKey);
    // !DECL 0x0040ac20 END
    // !DECL 0x0040b2f0 BEGIN
    virtual void OnEvent(ushort message, uint slot, uint paused);
    // !DECL 0x0040b2f0 END
    // !DECL 0x0040b410 BEGIN
    virtual void CDSApp_RouteSyntheticCloseEvent(ushort command, uint first, uint second);
    // !DECL 0x0040b410 END
    // !DECL 0x0040be10 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x0040be10 END
    // !DECL 0x0040f090 BEGIN
    static void* CreateObject();
    // !DECL 0x0040f090 END

    // !DECL 0x00411df0 BEGIN
    explicit CPauseDlg(CGame* currentGame);
    // !DECL 0x00411df0 END
};

STATIC_ASSERT(sizeof(CPauseDlg) == 0x7c);

#endif
