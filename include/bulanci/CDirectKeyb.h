#pragma once

#include "CDSObject.h"

#define DIRECTINPUT_VERSION 0x0300
#include <dxsdk_feb2007/Include/dinput.h>

class CDirectKeyb : public CDSObject {
    enum { ScanCodeCount = 256, KeyDown = 0x80 };
    uchar current[ScanCodeCount];
    uchar previous[ScanCodeCount];
    IDirectInputW* directInput;
    IDirectInputDeviceW* device;

public:
    DS_DECLARE_CLASS(0x810);
    virtual CDSObject* GetOwner() { return this; }
    enum KeyEdge { Unchanged, Pressed, Released };

    CDirectKeyb();
    virtual ClassRegEntry* GetObjectClassTable();
    virtual ~CDirectKeyb();

    void Poll();
    KeyEdge GetKeyEdge(uchar scanCode);
};
C_ASSERT(sizeof(CDirectKeyb) == 0x20c);
