#include "CNumCounter.h"

// !FUNC 0x00427020 BEGIN
/* 427020-427092 00072 */
void CNumCounter::UpdateDigit(int digit, bool* changed) {
    if (target[digit] == current[digit])
        return;
    if (increasing) {
        if (++current[digit] >= images[0]->dimensions.y)
            current[digit] = 0;
    } else {
        if (--current[digit] < 0)
            current[digit] = images[0]->dimensions.y - 1;
    }
    // OnTimer passes the same flag to all three digits.
    *changed = true;
}
// !FUNC 0x00427020 END

// !FUNC 0x004270a0 BEGIN
/* 4270A0-4270F3 00053 */
void CNumCounter::OnTimer(uint) {
    bool changed = false;
    UpdateDigit(0, &changed);
    UpdateDigit(1, &changed);
    UpdateDigit(2, &changed);
    if (!changed)
        Scheduler_SuspendSlot(0);
    else
        Invalidate(0, false);
}
// !FUNC 0x004270a0 END

// !FUNC 0x00427340 BEGIN
/* 427340-4273D4 00094 */
CNumCounter::CNumCounter() {}
// !FUNC 0x00427340 END

// !FUNC 0x004273e0 BEGIN
/* 4273E0-4273E6 00006 */
char** CNumCounter::GetObjectClassTable() {
    return reinterpret_cast<char**>(&DAT_004b3a44);
}
// !FUNC 0x004273e0 END

// !FUNC 0x004273f0 BEGIN
// !FUNC 0x004273f0 END

// !FUNC 0x00427400 BEGIN
// !FUNC 0x00427400 END

// !FUNC 0x00427410 BEGIN
// !FUNC 0x00427410 END

// !FUNC 0x00427420 BEGIN
// !FUNC 0x00427420 END

// !FUNC 0x00427430 BEGIN
// !FUNC 0x00427430 END

// !FUNC 0x00427740 BEGIN
/* 427740-4278BD 0017D */
void CNumCounter::CNumCounter_Render(uchar param_1) { STUB_BODY(); }
// !FUNC 0x00427740 END

// !FUNC 0x00427a80 BEGIN
CNumCounter* CNumCounter::CreateObject() {
    return new CNumCounter;
}
// !FUNC 0x00427a80 END

// !FUNC 0x00427af0 BEGIN
// !FUNC 0x00427af0 END

