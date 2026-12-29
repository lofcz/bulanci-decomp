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
    enum { ClassId = 0x810 };
    static ClassRegEntry classInfo;
    virtual CDSObject* GetOwner() { return this; }
    enum KeyEdge { Unchanged, Pressed, Released };

    CDirectKeyb();
    virtual ClassRegEntry* GetObjectClassTable();
    virtual ~CDirectKeyb();
    static void* __cdecl CreateObject();

    void Poll();
    KeyEdge GetKeyEdge(uchar scanCode);
};
STATIC_ASSERT(sizeof(CDirectKeyb) == 0x20c);
