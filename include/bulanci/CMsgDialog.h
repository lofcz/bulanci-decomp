#ifndef BULANCI_CMSGDIALOG_H
#define BULANCI_CMSGDIALOG_H

#include "CWindow.h"
#include "CDsString.h"

class CMsgDialog : public CWindow {
public:
    enum { ClassId = 0x7e5 };
    enum ButtonChoice { OkButton, CancelButton, ButtonCount };

    CMsgDialog() {}
    // !DECL 0x0040f2c0 BEGIN
    static ushort ShowModal(CDsString text);
    // !DECL 0x0040f2c0 END

    // !DECL 0x0040b760 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x0040b760 END
    // !DECL 0x0040be80 BEGIN
    CMsgDialog(CDsString message, uint choice);
    // !DECL 0x0040be80 END
    // !DECL 0x0040e780 BEGIN
    static void* CreateObject();
    // !DECL 0x0040e780 END
};

STATIC_ASSERT(sizeof(CMsgDialog) == 0x70);

#endif
