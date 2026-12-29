#include "CDirectKeyb.h"

// !PROLOGUE BEGIN
#include "CDSClassRegistry.h"
#include "CDSSimpleException.h"
#include "GameText.h"
#include <string.h>
#include <Guiddef.h>

#define DIRECTINPUT_VERSION 0x0300
#define DISCL_NONEXCLUSIVE 0x02
#define DISCL_BACKGROUND 0x08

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
CDirectKeyb::CDirectKeyb() {
    enum { InputCreated = 1, DeviceCreated = 2 };
    int created = 0;
    try {
        if (FAILED(DirectInputCreateW(appInstance, DIRECTINPUT_VERSION, &directInput, 0)))
            CDSSimpleException::CDSSimpleException_Throw(CDSException::DirectInputError, GameText::DirectInputError);
        created |= InputCreated;
        if (FAILED(directInput->CreateDevice(GUID_SysKeyboard, &device, 0)))
            CDSSimpleException::CDSSimpleException_Throw(CDSException::DirectInputError, GameText::DirectInputError);
        created |= DeviceCreated;
        if (FAILED(device->SetCooperativeLevel(mainWindow, DISCL_NONEXCLUSIVE | DISCL_BACKGROUND)))
            CDSSimpleException::CDSSimpleException_Throw(CDSException::DirectInputError, GameText::DirectInputError);
        if (FAILED(device->SetDataFormat(&c_dfDIKeyboard)))
            CDSSimpleException::CDSSimpleException_Throw(CDSException::DirectInputError, GameText::DirectInputError);
        if (FAILED(device->Acquire()))
            CDSSimpleException::CDSSimpleException_Throw(CDSException::DirectInputError, GameText::DirectInputError);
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
// !FUNC 0x00412302 END

// !FUNC 0x00412340 BEGIN
ClassRegEntry* CDirectKeyb::GetObjectClassTable() {
    return &directKeyboardClass;
}
// !FUNC 0x00412340 END

// !FUNC 0x00412350 BEGIN
CDirectKeyb::~CDirectKeyb() {
    device->Unacquire();
    device->Release();
    directInput->Release();
}
// !FUNC 0x00412350 END

// !FUNC 0x004123d0 BEGIN
void* __cdecl CDirectKeyb::CreateObject() {
    return new CDirectKeyb;
}
// !FUNC 0x004123d0 END

// !FUNC 0x00412440 BEGIN
// !FUNC 0x00412440 END

// !FUNC 0x00412160 BEGIN
void CDirectKeyb::CDirectKeyb_PollKeyboard() {
    memcpy(previous, current, sizeof(current));
    if (FAILED(device->GetDeviceState(sizeof(current), current)))
        CDSSimpleException::CDSSimpleException_Throw(CDSException::DirectInputError, GameText::DirectInputError);
}
// !FUNC 0x00412160 END

// !FUNC 0x004121a0 BEGIN
CDirectKeyb::KeyEdge CDirectKeyb::CDirectKeyb_GetKeyEdge(uchar scanCode) {
    if (current[scanCode] == previous[scanCode])
        return Unchanged;
    return (current[scanCode] & KeyDown) == KeyDown ? Pressed : Released;
}
// !FUNC 0x004121a0 END

// !FUNC 0x0047ba40 BEGIN
ClassRegEntry directKeyboardClass(0x810, &objectClass, CDirectKeyb::CreateObject);
// !FUNC 0x0047ba40 END

// !FUNC 0x0047e1b0 BEGIN
// !FUNC 0x0047e1b0 END
