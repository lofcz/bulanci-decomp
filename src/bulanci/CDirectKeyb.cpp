#include "CDirectKeyb.h"
#include "CDSClassRegistry.h"
#include "CDSSimpleException.h"
#include "GameText.h"
#include <string.h>

static inline void CheckInputResult(HRESULT result) {
    if (FAILED(result))
        CDSSimpleException::CDSSimpleException_Throw(CDSException::DirectInputError, GameText::DirectInputError);
}

CDirectKeyb::CDirectKeyb() {
    enum { InputCreated = 1, DeviceCreated = 2 };
    int created = 0;
    try {
        CheckInputResult(DirectInputCreateW(appInstance, DIRECTINPUT_VERSION, &directInput, NULL));
        created |= InputCreated;
        CheckInputResult(directInput->CreateDevice(GUID_SysKeyboard, &device, NULL));
        created |= DeviceCreated;
        CheckInputResult(device->SetCooperativeLevel(mainWindow, DISCL_NONEXCLUSIVE | DISCL_BACKGROUND));
        CheckInputResult(device->SetDataFormat(&c_dfDIKeyboard));
        CheckInputResult(device->Acquire());
        memset(current, 0, sizeof(current));
    } catch (CDSException*) {
        if (created & DeviceCreated)
            device->Release();
        if (created & InputCreated)
            directInput->Release();
        throw;
    }
}

ClassRegEntry* CDirectKeyb::GetObjectClassTable() {
    return &directKeyboardClass;
}

CDirectKeyb::~CDirectKeyb() {
    device->Unacquire();
    device->Release();
    directInput->Release();
}

void* __cdecl CDirectKeyb::CreateObject() {
    return new CDirectKeyb;
}

void CDirectKeyb::CDirectKeyb_PollKeyboard() {
    memcpy(previous, current, sizeof(current));
    CheckInputResult(device->GetDeviceState(sizeof(current), current));
}

CDirectKeyb::KeyEdge CDirectKeyb::CDirectKeyb_GetKeyEdge(uchar scanCode) {
    if (current[scanCode] == previous[scanCode])
        return Unchanged;
    return (current[scanCode] & KeyDown) == KeyDown ? Pressed : Released;
}

ClassRegEntry directKeyboardClass(CDirectKeyb::ClassId, &objectClass, CDirectKeyb::CreateObject);
