#pragma once

#include <globals.h>
#include "CWindow.h"

class CTcpIpConfig : public CWindow {
    enum { MaxAddressLength = 18 };
public:
    enum { ClassId = 0x7e2 };
    static ClassRegEntry classInfo;

    static void* __cdecl CreateObject();
    CTcpIpConfig();
    virtual ClassRegEntry* GetObjectClassTable();
};
