#ifndef _C_DIRECT_KEYB
#define _C_DIRECT_KEYB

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
    virtual CDSObject* GetOwner() { return this; }
    enum KeyEdge { Unchanged, Pressed, Released };

    // !DECL 0x004121d0 BEGIN
    CDirectKeyb();
    // !DECL 0x004121d0 END
    // !DECL 0x00412302 BEGIN
    // !DECL 0x00412302 END
    // !DECL 0x00412340 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x00412340 END
    // !DECL 0x00412350 BEGIN
    virtual ~CDirectKeyb();
    // !DECL 0x00412350 END
    // !DECL 0x004123d0 BEGIN
    static void* __cdecl CreateObject();
    // !DECL 0x004123d0 END
    // !DECL 0x00412440 BEGIN
    // !DECL 0x00412440 END

    // !DECL 0x00412160 BEGIN
    void CDirectKeyb_PollKeyboard();
    // !DECL 0x00412160 END
    // !DECL 0x004121a0 BEGIN
    KeyEdge CDirectKeyb_GetKeyEdge(uchar scanCode);
    // !DECL 0x004121a0 END
};
STATIC_ASSERT(sizeof(CDirectKeyb) == 0x20c);

#endif
