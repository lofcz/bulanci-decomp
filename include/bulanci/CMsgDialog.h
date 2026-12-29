#pragma once

#include "CWindow.h"
#include "CDsString.h"

class CMsgDialog : public CWindow {
public:
    DS_DECLARE_CLASS(CMsgDialog);
    enum ButtonChoice { OkButton, CancelButton, ButtonCount };

    CMsgDialog() {}
    static ushort ShowModal(CDsString text);

    CMsgDialog(CDsString message, uint choice);
};

C_ASSERT(sizeof(CMsgDialog) == 0x70);
