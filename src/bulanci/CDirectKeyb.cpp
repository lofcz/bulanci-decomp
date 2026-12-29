#include "CDirectKeyb.h"

// !PROLOGUE BEGIN
#include "CDSClassRegistry.h"
#include "CDSSimpleException.h"
#include <string.h>
#include <Guiddef.h>

// DirectInput 3 interfaces through the last methods used by the keyboard.
// The declarations follow dinput.h in the bundled DirectX SDK.
struct _DIDATAFORMAT;
struct DIDEVCAPS;
struct DIDEVICEOBJECTINSTANCEW;
struct DIDEVICEOBJECTDATA;
struct DIPROPHEADER;
typedef BOOL (__stdcall *LPDIENUMDEVICEOBJECTSCALLBACKW)(const DIDEVICEOBJECTINSTANCEW*, void*);

struct IUnknown {
    virtual HRESULT __stdcall QueryInterface(const GUID&, void**) = 0;
    virtual ulong __stdcall AddRef() = 0;
    virtual ulong __stdcall Release() = 0;
};

struct IDirectInputDeviceW : IUnknown {
    virtual HRESULT __stdcall GetCapabilities(DIDEVCAPS*) = 0;
    virtual HRESULT __stdcall EnumObjects(LPDIENUMDEVICEOBJECTSCALLBACKW, void*, DWORD) = 0;
    virtual HRESULT __stdcall GetProperty(const GUID&, DIPROPHEADER*) = 0;
    virtual HRESULT __stdcall SetProperty(const GUID&, const DIPROPHEADER*) = 0;
    virtual HRESULT __stdcall Acquire() = 0;
    virtual HRESULT __stdcall Unacquire() = 0;
    virtual HRESULT __stdcall GetDeviceState(DWORD, void*) = 0;
    virtual HRESULT __stdcall GetDeviceData(DWORD, DIDEVICEOBJECTDATA*, DWORD*, DWORD) = 0;
    virtual HRESULT __stdcall SetDataFormat(const _DIDATAFORMAT*) = 0;
    virtual HRESULT __stdcall SetEventNotification(HANDLE) = 0;
    virtual HRESULT __stdcall SetCooperativeLevel(HWND, DWORD) = 0;
};

struct IDirectInputW : IUnknown {
    virtual HRESULT __stdcall CreateDevice(const GUID&, IDirectInputDeviceW**, IUnknown*) = 0;
};

extern "C" HRESULT __stdcall DirectInputCreateW(HINSTANCE, DWORD, IDirectInputW**, IUnknown*);
extern "C" const GUID GUID_SysKeyboard;
extern "C" const _DIDATAFORMAT c_dfDIKeyboard;
// !PROLOGUE END

// !FUNC 0x004121d0 BEGIN
/* 4121D0-41233B 0016B, including the catch at 412302 and its terminal INT3 */
CDirectKeyb::CDirectKeyb() {
    enum { InputCreated = 1, DeviceCreated = 2 };
    enum { NonExclusive = 2, Background = 8 };
    int created = 0;
    try {
        if (DirectInputCreateW(DAT_004b3b18, 0x300, &directInput, 0) < 0)
            CDSSimpleException::CDSSimpleException_Throw(2003, 99);
        created |= InputCreated;
        if (directInput->CreateDevice(GUID_SysKeyboard, &device, 0) < 0)
            CDSSimpleException::CDSSimpleException_Throw(2003, 99);
        created |= DeviceCreated;
        if (device->SetCooperativeLevel(DAT_004b3b1c, NonExclusive | Background) < 0)
            CDSSimpleException::CDSSimpleException_Throw(2003, 99);
        if (device->SetDataFormat(&c_dfDIKeyboard) < 0)
            CDSSimpleException::CDSSimpleException_Throw(2003, 99);
        if (device->Acquire() < 0)
            CDSSimpleException::CDSSimpleException_Throw(2003, 99);
        memset(current, 0, sizeof(current));
    } catch (CDSException*) {
        if (created & DeviceCreated)
            device->Release();
        if (created & InputCreated)
            directInput->Release();
        throw;
    }
}
// !FUNC 0x004121d0 END

// !FUNC 0x00412302 BEGIN
/* 412302-41233B 00039 */
// The cleanup and rethrow belong to the constructor's code section.
// !FUNC 0x00412302 END

// !FUNC 0x00412340 BEGIN
/* 412340-412346 00006 */
ClassRegEntry* CDirectKeyb::GetObjectClassTable() {
    return &DAT_004b36ec;
}
// !FUNC 0x00412340 END

// !FUNC 0x00412350 BEGIN
/* 412350-4123C7 00077 */
CDirectKeyb::~CDirectKeyb() {
    device->Unacquire();
    device->Release();
    directInput->Release();
}
// !FUNC 0x00412350 END

// !FUNC 0x004123d0 BEGIN
/* 4123D0-412437 00067 */
void* __cdecl CDirectKeyb::CreateObject() {
    return new CDirectKeyb;
}
// !FUNC 0x004123d0 END

// !FUNC 0x00412440 BEGIN
/* 412440-41245E 0001E */
// Compiler-generated scalar deleting destructor.
// !FUNC 0x00412440 END

// !FUNC 0x00412160 BEGIN
/* 412160-4121A0 00040 */
// src: REASONED DirectInput polling preserves the preceding 256 scan codes.
void CDirectKeyb::CDirectKeyb_PollKeyboard() {
    memcpy(previous, current, sizeof(current));
    if (device->GetDeviceState(sizeof(current), current) < 0)
        CDSSimpleException::CDSSimpleException_Throw(2003, 99);
}
// !FUNC 0x00412160 END

// !FUNC 0x004121a0 BEGIN
/* 4121A0-4121C8 00028 */
// src: REASONED A changed scan code reports a press when the high bit is set.
CDirectKeyb::KeyEdge CDirectKeyb::CDirectKeyb_GetKeyEdge(uchar scanCode) {
    if (current[scanCode] == previous[scanCode])
        return Unchanged;
    return (current[scanCode] & 0x80) == 0x80 ? Pressed : Released;
}
// !FUNC 0x004121a0 END

// !FUNC 0x0047ba40 BEGIN
ClassRegEntry DAT_004b36ec(0x810, &DAT_004b7bfc, CDirectKeyb::CreateObject);
// !FUNC 0x0047ba40 END

// !FUNC 0x0047e1b0 BEGIN
// Compiler-generated cleanup for DAT_004b36ec.
// !FUNC 0x0047e1b0 END
