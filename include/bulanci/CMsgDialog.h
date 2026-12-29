#pragma once

#include "CWindow.h"
#include "CDsString.h"

class CMsgDialog : public CWindow {
public:
    enum { ClassId = 0x7e5 };
    static ClassRegEntry classInfo;
    enum ButtonChoice { OkButton, CancelButton, ButtonCount };

    CMsgDialog() {}
    static ushort ShowModal(CDsString text);

    virtual ClassRegEntry* GetObjectClassTable();
    CMsgDialog(CDsString message, uint choice);
    static void* CreateObject();
};

STATIC_ASSERT(sizeof(CMsgDialog) == 0x70);
