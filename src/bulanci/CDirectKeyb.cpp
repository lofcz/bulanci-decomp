#include "CDirectKeyb.h"

// !PROLOGUE BEGIN
#include "CDSSimpleException.h"
#include <string.h>

struct KeyboardDevice {
    struct Methods {
        void* preceding[9];
        HRESULT (__stdcall *GetDeviceState)(KeyboardDevice*, DWORD, void*);
    } *methods;
};
// !PROLOGUE END


// !FUNC 0x00412302 BEGIN
/* 412302-41233A 00038 */
uchar CDirectKeyb::Catch_00412302() { STUB_BODY(); return 0; }
// !FUNC 0x00412302 END

// !FUNC 0x00412340 BEGIN
/* 412340-412346 00006 */
uchar* CDirectKeyb::CDirectKeyb_GetClassTable() {
    return reinterpret_cast<uchar*>(&DAT_004b36ec);
}
// !FUNC 0x00412340 END

// !FUNC 0x00412350 BEGIN
/* 412350-4123C7 00077 */
uchar CDirectKeyb::CDirectKeyb_dtor(uint* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00412350 END

// !FUNC 0x00412440 BEGIN
/* 412440-41245E 0001E */
void* CDirectKeyb::CDirectKeyb_ScalarDeletingDtor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00412440 END

// !FUNC 0x00412160 BEGIN
/* 412160-4121A0 00040 */
void CDirectKeyb::CDirectKeyb_PollKeyboard() {
    memcpy(previous, current, sizeof(current));
    if (device->methods->GetDeviceState(device, sizeof(current), current) < 0)
        CDSSimpleException::CDSSimpleException_Throw(2003, 99);
}
// !FUNC 0x00412160 END

// !FUNC 0x004121a0 BEGIN
/* 4121A0-4121C8 00028 */
CDirectKeyb::KeyEdge CDirectKeyb::CDirectKeyb_GetKeyEdge(uchar scanCode) {
    if (current[scanCode] == previous[scanCode])
        return Unchanged;
    return (current[scanCode] & 0x80) == 0x80 ? Pressed : Released;
}
// !FUNC 0x004121a0 END

