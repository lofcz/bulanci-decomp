#include "CSwitch.h"
#include "_Globals.h"

// !FUNC 0x00423950 BEGIN
/* 423950-4239DF 0008F */
void CSwitch::CSwitch_dtor(uchar param_1) { STUB_BODY(); }
// !FUNC 0x00423950 END

// !FUNC 0x004239e0 BEGIN
/* 4239E0-4239E6 00006 */
uchar* CSwitch::CSwitch_GetClassTable() {
    return reinterpret_cast<uchar*>(&DAT_004b3970);
}
// !FUNC 0x004239e0 END

// !FUNC 0x004239f0 BEGIN
/* 4239F0-423A00 00010 */
void CSwitch::CSwitch_OnFocusChange(uint, ushort action) {
    if (action == 1)
        ClaimModalFocusOnPress();
}
// !FUNC 0x004239f0 END

// !FUNC 0x00423ad0 BEGIN
/* 423AD0-423AD8 00008 */
uchar CSwitch::CSwitch_ScalarDeletingDtor_thunk_Sub68(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00423ad0 END

// !FUNC 0x00423ae0 BEGIN
/* 423AE0-423AE8 00008 */
uchar CSwitch::CSwitch_ScalarDeletingDtor_thunk_Sub10(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00423ae0 END

// !FUNC 0x00423af0 BEGIN
/* 423AF0-423AF8 00008 */
uchar CSwitch::CSwitch_ScalarDeletingDtor_thunk_Sub18(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00423af0 END

// !FUNC 0x00423b00 BEGIN
/* 423B00-423B08 00008 */
uchar CSwitch::CSwitch_ScalarDeletingDtor_thunk_Sub4(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00423b00 END

// !FUNC 0x00423b30 BEGIN
/* 423B30-423B4E 0001E */
void* CSwitch::CSwitch_ScalarDeletingDtor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00423b30 END

// !FUNC 0x00423ef0 BEGIN
/* 423EF0-423F1F 0002F */
void CSwitch::CSwitch_PlayIdleTrack() {
    if (player.Scheduler_GetEventSlot(0)->flags & IDSUpdated::EventSlot::Suspended) {
        player.SetCurrentTrack(1, 1);
        player.TM_Play(0);
    }
}
// !FUNC 0x00423ef0 END

// !FUNC 0x00423f20 BEGIN
/* 423F20-423F6E 0004E */
void CSwitch::PlayHoverTrack() {
    if (player.Scheduler_GetEventSlot(0)->flags & IDSUpdated::EventSlot::Suspended) {
        player.SetCurrentTrack(0, 1);
        player.TM_Play(0);
        _Globals::CDSAudioPlayer_PlayAndRelease(
            _Globals::TriggerBankSample(1, 0, 0, 0, 0, true), false);
    }
}
// !FUNC 0x00423f20 END

// !FUNC 0x004244a0 BEGIN
/* 4244A0-424519 00079 */
uchar CSwitch::CSwitch_DefaultCtor(uchar param_1, uint param_2) { STUB_BODY(); return 0; }
// !FUNC 0x004244a0 END

// !FUNC 0x00424cf0 BEGIN
/* 424CF0-424D01 00011 */
void CSwitch::OnMouseEnter(const int*) {
    if (!pressed)
        PlayHoverTrack();
}
// !FUNC 0x00424cf0 END

// !FUNC 0x00424d10 BEGIN
/* 424D10-424D21 00011 */
void CSwitch::OnMouseLeave(const int*) {
    if (!pressed)
        CSwitch_PlayIdleTrack();
}
// !FUNC 0x00424d10 END

// !FUNC 0x00424dc0 BEGIN
/* 424DC0-424E09 00049 */
void CSwitch::OnEvent(ushort message, uint first, uint second) {
    CDSView::OnEvent(message, first, second);
    CSwitch* sender = reinterpret_cast<CSwitch*>(first);
    if (message == 0xc8 && sender != this && sender->group == group && pressed) {
        pressed = 0;
        CSwitch_PlayIdleTrack();
    }
}
// !FUNC 0x00424dc0 END

// !FUNC 0x00424e10 BEGIN
/* 424E10-424E67 00057 */
void CSwitch::CSwitch_OnAnimEnd(uint param_1, short param_2) { STUB_BODY(); }
// !FUNC 0x00424e10 END

// !FUNC 0x00425260 BEGIN
/* 425260-425292 00032 */
uchar CSwitch::CSwitch_OnMouseClick(uint param_1, uchar param_2) { STUB_BODY(); return 0; }
// !FUNC 0x00425260 END

// !FUNC 0x00424bc0 BEGIN
/* 424BC0-424CED 0012D */
void* CSwitch::CSwitch_ctor(int param_1, int param_2, uchar param_3, ushort param_4) { STUB_BODY(); return 0; }
// !FUNC 0x00424bc0 END

