#pragma once

#include "CDSObject.h"

#define DIK_Q 0x10
#define DIK_E 0x12
#define DIK_I 0x17
#define DIK_A 0x1e
#define DIK_S 0x1f
#define DIK_D 0x20
#define DIK_F 0x21
#define DIK_J 0x24
#define DIK_K 0x25
#define DIK_L 0x26
#define DIK_C 0x2e
#define DIK_N 0x31
#define DIK_M 0x32
#define DIK_SPACE 0x39
#define DIK_NUMPAD8 0x48
#define DIK_NUMPAD4 0x4b
#define DIK_NUMPAD5 0x4c
#define DIK_NUMPAD6 0x4d
#define DIK_NUMPAD1 0x4f
#define DIK_NUMPAD0 0x52
#define DIK_UP 0xc8
#define DIK_LEFT 0xcb
#define DIK_RIGHT 0xcd
#define DIK_DOWN 0xd0

struct IDirectInputW;
struct IDirectInputDeviceW;

class CDirectKeyb : public CDSObject {
    enum { ScanCodeCount = 256, KeyDown = 0x80 };
    uchar current[ScanCodeCount];
    uchar previous[ScanCodeCount];
    IDirectInputW* directInput;
    IDirectInputDeviceW* device;
public:
    enum { ClassId = 0x810 };
    virtual CDSObject* GetOwner() { return this; }
    enum KeyEdge { Unchanged, Pressed, Released };

    CDirectKeyb();
    virtual ClassRegEntry* GetObjectClassTable();
    virtual ~CDirectKeyb();
    static void* __cdecl CreateObject();

    void CDirectKeyb_PollKeyboard();
    KeyEdge CDirectKeyb_GetKeyEdge(uchar scanCode);
};
STATIC_ASSERT(sizeof(CDirectKeyb) == 0x20c);
