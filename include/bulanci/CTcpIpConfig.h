#ifndef _C_TCP_IP_CONFIG
#define _C_TCP_IP_CONFIG

#include <globals.h>

#include "CWindow.h"

class CTcpIpConfig : public CWindow {
    enum { MaxAddressLength = 18 };

public:
    enum { ClassId = 0x7e2 };

    // !DECL 0x0040e810 BEGIN
    static void* __cdecl CreateObject();
    // !DECL 0x0040e810 END
    // !DECL 0x0040c060 BEGIN
    CTcpIpConfig();
    // !DECL 0x0040c060 END
    // !DECL 0x0040c2c0 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x0040c2c0 END
};

#endif
