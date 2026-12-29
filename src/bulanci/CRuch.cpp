#include "CRuch.h"
#include "CDSClassRegistry.h"
#include "CDSApp.h"
#include "Runtime.h"

// !FUNC 0x0047c0e0 BEGIN
ClassRegEntry ruchClass(0x7d2, reinterpret_cast<ClassRegEntry*>(&DAT_004b3bac),
    CRuch::CreateObject);
// !FUNC 0x0047c0e0 END

// !FUNC 0x0047e400 BEGIN
// Compiler-generated cleanup for ruchClass.
// !FUNC 0x0047e400 END

// !FUNC 0x0047c110 BEGIN
CDSInterfaceLink ruchUpdated(&ruchClass, &DAT_004b7c40,
    CastClassInterface<CRuch, IDSUpdated>);
// !FUNC 0x0047c110 END

// !FUNC 0x0047e410 BEGIN
// Compiler-generated cleanup for ruchUpdated.
// !FUNC 0x0047e410 END

// !FUNC 0x00423c20 BEGIN
/* 423C20-423D00 000E0 */
CRuch::CRuch() {
    const RECT& viewport = DAT_004b3b88->*(&CRuch::bounds);
    int width = viewport.right - viewport.left;
    int height = viewport.bottom - viewport.top;
    int x = Runtime::MSVCRT::_rand() * width / 32768;
    bounds.left = x;
    bounds.top = 0;
    bounds.right = x + 1;
    bounds.bottom = height;
    Hide();
    Scheduler_RegisterEventSlot(0, Runtime::MSVCRT::_rand() * 4001 / 32768,
                                EventSlot::TrackTime | EventSlot::Repeat);
}
// !FUNC 0x00423c20 END

// !FUNC 0x00423d00 BEGIN
/* 423D00-423D06 00006 */
char** CRuch::GetObjectClassTable() {
    return reinterpret_cast<char**>(&ruchClass);
}
// !FUNC 0x00423d00 END

// !FUNC 0x00423d10 BEGIN
// !FUNC 0x00423d10 END

// !FUNC 0x00423d70 BEGIN
// !FUNC 0x00423d70 END

// !FUNC 0x00423d80 BEGIN
// !FUNC 0x00423d80 END

// !FUNC 0x00423d90 BEGIN
// !FUNC 0x00423d90 END

// !FUNC 0x00423da0 BEGIN
// !FUNC 0x00423da0 END

// !FUNC 0x00423dc0 BEGIN
// !FUNC 0x00423dc0 END

// !FUNC 0x00423de0 BEGIN
/* 423DE0-423E5E 0007E */
void CRuch::OnTimer(uint) {
    if (viewFlags & Visible) {
        Scheduler_SetEventDelayMs(0, Runtime::MSVCRT::_rand() * 4001 / 32768);
        Hide();
        const RECT& viewport = DAT_004b3b88->*(&CRuch::bounds);
        int lastColumn = viewport.right - viewport.left - 1;
        SetPosition(Runtime::MSVCRT::_rand() * (lastColumn + 1) / 32768, 0);
    } else {
        Scheduler_SetEventDelayMs(0, 100);
        Show();
    }
}
// !FUNC 0x00423de0 END

// !FUNC 0x00423e60 BEGIN
/* 423E60-423E95 00035 */
void CRuch::Render() {
    static_cast<CDSApp*>(DAT_004b3b88)->GetBackBuffer()->DrawVerticalLine(
        screenBounds.left, screenBounds.top, screenBounds.bottom, 0x3f3f3f, 0xffffff);
}
// !FUNC 0x00423e60 END

// !FUNC 0x00423ea0 BEGIN
void CRuch::SetEnabled(bool enabled) {
    if (enabled) {
        if (Scheduler_GetEventSlot(0)->flags & EventSlot::Suspended)
            Scheduler_ResumeSlot(0, -1);
    } else {
        Hide();
        if (!(Scheduler_GetEventSlot(0)->flags & EventSlot::Suspended))
            Scheduler_SuspendSlot(0);
    }
}
// !FUNC 0x00423ea0 END

// !FUNC 0x00424430 BEGIN
/* 424430-424497 00067 */
void* CRuch::CreateObject() {
    return new CRuch;
}
// !FUNC 0x00424430 END

