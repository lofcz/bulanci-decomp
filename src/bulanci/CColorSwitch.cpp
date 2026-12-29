#include "CColorSwitch.h"

extern "C" const CDSObject::Vtable CColorSwitch_vftable;
extern "C" const void* const CColorSwitch_streamableVftable[];
extern "C" const void* const CColorSwitch_eventVftable[];
extern "C" const void* const CColorSwitch_userDataVftable[];

inline CColorSwitch::CColorSwitch() {
    objectVtable = &CColorSwitch_vftable;
    streamableVtable = CColorSwitch_streamableVftable;
    eventVtable = reinterpret_cast<const EventVtable*>(CColorSwitch_eventVftable);
    userDataVtable = CColorSwitch_userDataVftable;
    image = 0;
}

// !FUNC 0x0040aa10 BEGIN
/* 40AA10-40AA31 00021 */
uchar CColorSwitch::CColorSwitch_OnEvent(short param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0040aa10 END

// !FUNC 0x0040aa40 BEGIN
/* 40AA40-40AA5A 0001A */
void CColorSwitch::CColorSwitch_SetSelected(uchar index) {
    if (selected != index) {
        selected = index;
        viewVtable()->invalidate(this, 0, false);
    }
}
// !FUNC 0x0040aa40 END

// !FUNC 0x0040aa60 BEGIN
/* 40AA60-40AA70 00010 */
uchar CColorSwitch::CColorSwitch_SetSelectedFromPtr(uchar* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0040aa60 END

// !FUNC 0x0040b950 BEGIN
/* 40B950-40B956 00006 */
uchar* CColorSwitch::CColorSwitch_GetTypeDescriptor() {
    return reinterpret_cast<uchar*>(&DAT_004b3640);
}
// !FUNC 0x0040b950 END

// !FUNC 0x0040b960 BEGIN
/* 40B960-40B968 00008 */
uchar CColorSwitch::CColorSwitch_AdjustorThunk04_Dtor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0040b960 END

// !FUNC 0x0040b970 BEGIN
/* 40B970-40B978 00008 */
uchar CColorSwitch::CColorSwitch_AdjustorThunk10_Dtor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0040b970 END

// !FUNC 0x0040b980 BEGIN
/* 40B980-40B988 00008 */
uchar CColorSwitch::CColorSwitch_AdjustorThunk18_Dtor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0040b980 END

// !FUNC 0x0040b990 BEGIN
/* 40B990-40B9EE 0005E */
void CColorSwitch::CColorSwitch_dtor(uchar param_1) { STUB_BODY(); }
// !FUNC 0x0040b990 END

// !FUNC 0x0040ccd0 BEGIN
/* 40CCD0-40CDFA 0012A */
void CColorSwitch::CColorSwitch_Render(void* param_1) { STUB_BODY(); }
// !FUNC 0x0040ccd0 END

// !FUNC 0x0040ce00 BEGIN
/* 40CE00-40CE45 00045 */
uchar CColorSwitch::CColorSwitch_OnMouseClick(int* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0040ce00 END

// !FUNC 0x0040ebf0 BEGIN
/* 40EBF0-40EC7D 0008D */
CColorSwitch* CColorSwitch::Create() {
    return new CColorSwitch;
}
// !FUNC 0x0040ebf0 END

// !FUNC 0x0040ec80 BEGIN
/* 40EC80-40EC9E 0001E */
void* CColorSwitch::CColorSwitch_vDtor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0040ec80 END

// !FUNC 0x004100d0 BEGIN
/* 4100D0-4101C8 000F8 */
void* CColorSwitch::CColorSwitch_BuildAt(uint param_1, uint param_2, void* param_3) { STUB_BODY(); return 0; }
// !FUNC 0x004100d0 END

