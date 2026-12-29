#pragma once

#include <globals.h>
#include "CWindow.h"

class CTcpIpConfig : public CWindow {
    enum { DialogWidth = 312 };
    enum { MaxAddressLength = 18 };

public:
    DS_DECLARE_CLASS(CTcpIpConfig);

    CTcpIpConfig();
};
