#include "CNumEdit.h"

// !PROLOGUE BEGIN
#include "CDSClassRegistry.h"
// !PROLOGUE END


// !FUNC 0x004031a0 BEGIN
/* 4031A0-4031AF 0000F */
void CNumEdit::SaveViewData(void* data) {
    *static_cast<int*>(data) = value;
}
// !FUNC 0x004031a0 END

// !FUNC 0x00404550 BEGIN
/* 404550-404587 00037 */
bool CNumEdit::CanLoseFocus(int reason) {
    if ((viewFlags & Visible) && static_cast<ushort>(reason) == 0x8002)
        return value >= minimum && value <= maximum;
    return true;
}
// !FUNC 0x00404550 END

// !FUNC 0x00406290 BEGIN
/* 406290-4062F7 00067 */
bool CNumEdit::AcceptText(CDsString proposed) {
    value = proposed.ToInt();
    return true;
}
// !FUNC 0x00406290 END

// !FUNC 0x00406750 BEGIN
/* 406750-406756 00006 */
ClassRegEntry* CNumEdit::GetObjectClassTable() {
    return &DAT_004b3414;
}
// !FUNC 0x00406750 END

// !FUNC 0x00407220 BEGIN
/* 407220-4072AD 0008D */
void CNumEdit::CNumEdit_SetValue(int number) {
    CDsString formatted;
    formatted.Assign(static_cast<long>(number));
    SetText(formatted, true);
}
// !FUNC 0x00407220 END

// !FUNC 0x004073e0 BEGIN
/* 4073E0-40745B 0007B */
void* __cdecl CNumEdit::CreateObject() {
    return new CNumEdit;
}
// !FUNC 0x004073e0 END

// !FUNC 0x00407d50 BEGIN
/* 407D50-407DD7 00087 */
CNumEdit::CNumEdit(ViewRect rect, int lengthLimit, int lower, int upper, uint charSpacing)
    : CEdit(rect, lengthLimit, charSpacing, 0, 0x100af) {
    options |= 0x40;
    value = minimum = lower;
    maximum = upper;
}
// !FUNC 0x00407d50 END

// !FUNC 0x00407de0 BEGIN
/* 407DE0-407DFC 0001C */
bool CNumEdit::CDSView_OnChar(uchar character) {
    if (character >= '0' && character <= '9')
        return CEdit::CDSView_OnChar(character);
    return false;
}
// !FUNC 0x00407de0 END

// !FUNC 0x00407e00 BEGIN
/* 407E00-407E0F 0000F */
void CNumEdit::LoadViewData(const void* data) {
    CNumEdit_SetValue(*static_cast<const int*>(data));
}
// !FUNC 0x00407e00 END

// !FUNC 0x0047b2c0 BEGIN
ClassRegEntry DAT_004b3414(0x7f6, &DAT_004b33f4, CNumEdit::CreateObject);
// !FUNC 0x0047b2c0 END

// !FUNC 0x0047df30 BEGIN
// Compiler-generated cleanup for DAT_004b3414.
// !FUNC 0x0047df30 END
