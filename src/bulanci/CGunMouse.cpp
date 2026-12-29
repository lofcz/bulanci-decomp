#include "CGunMouse.h"

// !PROLOGUE BEGIN
#include <stddef.h>
#include "_Globals.h"
// !PROLOGUE END

// !FUNC 0x004238e0 BEGIN
/* 4238E0-4238F2 00012 */
void CGunMouse::CGunMouse_Deactivate() {
    active = false;
    reinterpret_cast<_Globals*>(player)->TM_PauseAndStampClock();
}
// !FUNC 0x004238e0 END

// !FUNC 0x00423900 BEGIN
/* 423900-42394F 0004F */
void CGunMouse::MoveObserver::NotifyMove(CDSFlxFile*, const CGunMousePoint& delta) {
    // The animation registers this observer at +0xc. Erase promotes the
    // accumulated offset and clears hasPendingMove at each frame boundary.
    CGunMouse* mouse = reinterpret_cast<CGunMouse*>(
        reinterpret_cast<uchar*>(this) - offsetof(CGunMouse, observer));
    if (mouse->hasPendingMove) {
        mouse->pendingOffset.x += delta.x;
        mouse->pendingOffset.y += delta.y;
    } else {
        mouse->pendingOffset.x = mouse->offset.x + delta.x;
        mouse->pendingOffset.y = mouse->offset.y + delta.y;
    }
    mouse->hasPendingMove = true;
}
// !FUNC 0x00423900 END

// !FUNC 0x00423ac0 BEGIN
/* 423AC0-423AC8 00008 */
void CGunMouseCoordQueue::Clear() {
    count = 0;
}
// !FUNC 0x00423ac0 END

// !FUNC 0x00423b50 BEGIN
/* 423B50-423BC1 00071 */
uchar CGunMouse::CGunMouse_Activate(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00423b50 END

// !FUNC 0x00423bd0 BEGIN
/* 423BD0-423C1E 0004E */
uchar CGunMouse::CGunMouse_OnAnimTick(uint param_1, short param_2) { STUB_BODY(); return 0; }
// !FUNC 0x00423bd0 END

// !FUNC 0x00424370 BEGIN
/* 424370-4243AB 0003B */
bool CGunMouseCoordQueue::Push(const CGunMousePoint& point) {
    if (count < capacity) {
        int tail = head + count;
        if (tail >= capacity)
            tail -= capacity;
        CGunMousePoint& target = points[tail];
        target.x = point.x;
        target.y = point.y;
        ++count;
        return true;
    }
    return false;
}
// !FUNC 0x00424370 END

// !FUNC 0x004243b0 BEGIN
/* 4243B0-4243F1 00041 */
bool CGunMouseCoordQueue::Pop(CGunMousePoint& point) {
    if (count) {
        const int index = head++;
        const CGunMousePoint& source = points[index];
        point.x = source.x;
        point.y = source.y;
        if (head == capacity)
            head = 0;
        --count;
        return true;
    }
    return false;
}
// !FUNC 0x004243b0 END

// !FUNC 0x00424610 BEGIN
/* 424610-4249A7 00397 */
void CGunMouse::CGunMouse_Draw(void* param_1) { STUB_BODY(); }
// !FUNC 0x00424610 END

// !FUNC 0x004249b0 BEGIN
/* 4249B0-424BC0 00210 */
void CGunMouse::CGunMouse_Erase(uchar param_1) { STUB_BODY(); }
// !FUNC 0x004249b0 END

// !FUNC 0x00425730 BEGIN
/* 425730-425846 00116 */
void CGunMouse::CGunMouse_dtor(uchar param_1) { STUB_BODY(); }
// !FUNC 0x00425730 END

// !FUNC 0x00425850 BEGIN
/* 425850-425856 00006 */
uchar* CGunMouse::CGunMouse_GetClassTable() {
    return reinterpret_cast<uchar*>(&DAT_004b393c);
}
// !FUNC 0x00425850 END

// !FUNC 0x00425860 BEGIN
/* 425860-425868 00008 */
uchar CGunMouse::CGunMouse_ScalarDeletingDtor_thunk(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00425860 END

// !FUNC 0x004262a0 BEGIN
/* 4262A0-4262BE 0001E */
void* CGunMouse::CGunMouse_ScalarDeletingDtor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x004262a0 END


