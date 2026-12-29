#include "CDirectKeyb.h"

// !PROLOGUE BEGIN
#include "CDSSimpleException.h"
#include <string.h>

extern "C" HRESULT __stdcall DirectInputCreateW(HINSTANCE, DWORD, IDirectInputW**, IUnknown*);
// !PROLOGUE END

// !FUNC 0x004121d0 BEGIN
/* 4121D0-412302 00132 */
CDirectKeyb::CDirectKeyb() {
    enum { InputCreated = 1, DeviceCreated = 2 };
    enum { NonExclusive = 2, Background = 8 };
    int created = 0;
    try {
        if (DirectInputCreateW(DAT_004b3b18, 0x300, &directInput, 0) < 0)
            CDSSimpleException::CDSSimpleException_Throw(2003, 99);
        created |= InputCreated;
        if (directInput->methods->CreateDevice(directInput, DAT_00486d70, &device, 0) < 0)
            CDSSimpleException::CDSSimpleException_Throw(2003, 99);
        created |= DeviceCreated;
        if (device->methods->SetCooperativeLevel(device, DAT_004b3b1c, NonExclusive | Background) < 0)
            CDSSimpleException::CDSSimpleException_Throw(2003, 99);
        if (device->methods->SetDataFormat(device, &DAT_0048af54) < 0)
            CDSSimpleException::CDSSimpleException_Throw(2003, 99);
        if (device->methods->Acquire(device) < 0)
            CDSSimpleException::CDSSimpleException_Throw(2003, 99);
        memset(current, 0, sizeof(current));
    } catch (CDSException*) {
        if (created & DeviceCreated)
            device->methods->Release(device);
        if (created & InputCreated)
            directInput->methods->Release(directInput);
        throw;
    }
}
// !FUNC 0x004121d0 END

// !FUNC 0x00412302 BEGIN
/* 412302-41233A 00038 */
// Compiler-generated cleanup block in CDirectKeyb::CDirectKeyb.
// !FUNC 0x00412302 END

// !FUNC 0x00412340 BEGIN
/* 412340-412346 00006 */
char** CDirectKeyb::GetObjectClassTable() {
    return reinterpret_cast<char**>(&DAT_004b36ec);
}
// !FUNC 0x00412340 END

// !FUNC 0x00412350 BEGIN
/* 412350-4123C7 00077 */
CDirectKeyb::~CDirectKeyb() {
    device->methods->Unacquire(device);
    device->methods->Release(device);
    directInput->methods->Release(directInput);
}
// !FUNC 0x00412350 END

// !FUNC 0x004123d0 BEGIN
/* 4123D0-412437 00067 */
CDirectKeyb* CDirectKeyb::CreateObject() {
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
    if (device->methods->GetDeviceState(device, sizeof(current), current) < 0)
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

