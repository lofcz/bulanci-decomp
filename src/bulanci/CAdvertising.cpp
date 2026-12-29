#include "CAdvertising.h"

namespace {
    struct WindowCleanup {
        CWindow* window;
        ~WindowCleanup() { window->CWindow::~CWindow(); }
    };
}

// !FUNC 0x0040aca0 BEGIN
/* 40ACA0-40ACB4 00014 */
void CAdvertising::ArmDismissTimer(uint delayMs) {
    Scheduler_RegisterEventSlot(0, delayMs, EventSlot::TrackTime | EventSlot::Repeat);
}
// !FUNC 0x0040aca0 END

// !FUNC 0x0040acc0 BEGIN
/* 40ACC0-40ACD9 00019 */
bool CAdvertising::CAdvertising_Dismiss() {
    PostEvent(0x100, 0x8003, 0, 0);
    return true;
}
// !FUNC 0x0040acc0 END

// !FUNC 0x0040b4b0 BEGIN
/* 40B4B0-40B4C8 00018 */
void CAdvertising::OnTimer(uint) {
    CAdvertising_Dismiss();
    Scheduler_SuspendSlot(0);
}
// !FUNC 0x0040b4b0 END

// !FUNC 0x0040b4d0 BEGIN
/* 40B4D0-40B4F8 00028 */
void CAdvertising::OnMouseDown(const int* point, ushort buttons) {
    CDSView::OnMouseDown(point, buttons);
    if (!dismissBlocked)
        CAdvertising_Dismiss();
}
// !FUNC 0x0040b4d0 END

// !FUNC 0x0040b500 BEGIN
/* 40B500-40B538 00038 */
bool CAdvertising::CDSView_OnKeyDown(uchar key, bool repeat) {
    if (CWindow::CDSView_OnKeyDown(key, repeat))
        return true;
    if (dismissBlocked)
        return false;
    return CAdvertising_Dismiss();
}
// !FUNC 0x0040b500 END

// !FUNC 0x0040e5f0 BEGIN
/* 40E5F0-40E706 00116 */
// !FUNC 0x0040e5f0 END

// !FUNC 0x0040e710 BEGIN
/* 40E710-40E716 00006 */
char** CAdvertising::GetObjectClassTable() {
    return reinterpret_cast<char**>(&DAT_004b36cc);
}
// !FUNC 0x0040e710 END

// !FUNC 0x0040e720 BEGIN
/* 40E720-40E728 00008 */
uchar CAdvertising::CAdvertising_ScalarDeletingDtor_thunk_Sub10(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0040e720 END

// !FUNC 0x0040e730 BEGIN
/* 40E730-40E738 00008 */
uchar CAdvertising::CAdvertising_ScalarDeletingDtor_thunk_Sub70(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0040e730 END

// !FUNC 0x0040e740 BEGIN
/* 40E740-40E748 00008 */
uchar CAdvertising::deleting_destructor_thunk_0x18(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0040e740 END


// !FUNC 0x0040fb70 BEGIN
/* 40FB70-40FB8E 0001E */
void* CAdvertising::ScalarDeletingDtor(uint flags) {
    CAdvertising_dtor();
    if (flags & 1)
        ::operator delete(this);
    return this;
}
// !FUNC 0x0040fb70 END

// !FUNC 0x0040fe30 BEGIN
/* 40FE30-40FF1C 000EC */
uchar CAdvertising::LoadSplashImage(uint param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0040fe30 END

// !FUNC 0x00401a10 BEGIN
/* 401A10-401A6A 0005A */
void CAdvertising::CAdvertising_dtor() {
    WindowCleanup cleanup = { this };
    static_cast<IDSUpdated*>(this)->IDSUpdated::~IDSUpdated();
}
// !FUNC 0x00401a10 END

// !FUNC 0x0040f250 BEGIN
CAdvertising* CAdvertising::CreateObject() {
    return new CAdvertising;
}
// !FUNC 0x0040f250 END
