#include "CColorSet.h"

// !FUNC 0x0040aed0 BEGIN
/* 40AED0-40AFCB 000FB */
void CColorSet::CColorSet_Render(void* param_1) { STUB_BODY(); }
// !FUNC 0x0040aed0 END

// !FUNC 0x0040b780 BEGIN
/* 40B780-40B786 00006 */
char** CColorSet::GetObjectClassTable() {
    return reinterpret_cast<char**>(&DAT_004b3558);
}
// !FUNC 0x0040b780 END

// !FUNC 0x0040b790 BEGIN
// Generated from the virtual destructor.
// !FUNC 0x0040b790 END

// !FUNC 0x0040b7a0 BEGIN
// Generated from the virtual destructor.
// !FUNC 0x0040b7a0 END

// !FUNC 0x0040b7b0 BEGIN
// Generated from the virtual destructor.
// !FUNC 0x0040b7b0 END

// !FUNC 0x0040b7c0 BEGIN
// Generated from the virtual destructor.
// !FUNC 0x0040b7c0 END

// !FUNC 0x0040cc60 BEGIN
/* 40CC60-40CCB5 00055 */
void CColorSet::SetColorIndex(uchar index) {
    if (index > 7)
        index = 7;
    if (index != colorIndex) {
        colorIndex = index;
        Invalidate(0, false);
        IDSEventHandler::SendEventIfPresent(static_cast<IDSEventHandler*>(parent),
            0x400, 0xd1, (colorIndex << 8) + team, 0);
    }
}
// !FUNC 0x0040cc60 END

// !FUNC 0x0040ccc0 BEGIN
/* 40CCC0-40CCD0 00010 */
void CColorSet::LoadViewData(const void* data) {
    SetColorIndex(*static_cast<const uchar*>(data));
}
// !FUNC 0x0040ccc0 END

CColorSet::CColorSet() {}

// !FUNC 0x0040e9f0 BEGIN
/* 40E9F0-40EA7D 0008D */
CColorSet* CColorSet::Create() {
    return new CColorSet;
}
// !FUNC 0x0040e9f0 END

// !FUNC 0x0040ea80 BEGIN
// Generated from the virtual destructor.
// !FUNC 0x0040ea80 END

// !FUNC 0x0040f580 BEGIN
/* 40F580-40F60B 0008B */
uchar CColorSet::CColorSet_OnMouseDown(int* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0040f580 END

// !FUNC 0x0040ffd0 BEGIN
/* 40FFD0-4100C3 000F3 */
void* CColorSet::CColorSet_ctor_slotPillar(int param_1, int param_2, uchar param_3) { STUB_BODY(); return 0; }
// !FUNC 0x0040ffd0 END

