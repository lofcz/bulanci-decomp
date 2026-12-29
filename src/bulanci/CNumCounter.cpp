#include "CNumCounter.h"

// !FUNC 0x00427020 BEGIN
/* 427020-427092 00072 */
void CNumCounter::CNumCounter_UpdateDigit(int digit, bool* changed) {
    if (target[digit] == current[digit])
        return;
    if (increasing) {
        if (++current[digit] >= sets[0]->count)
            current[digit] = 0;
    } else {
        if (--current[digit] < 0)
            current[digit] = sets[0]->count - 1;
    }
    // OnTimerTick passes the same flag to all three digits.
    *changed = true;
}
// !FUNC 0x00427020 END

// !FUNC 0x004270a0 BEGIN
/* 4270A0-4270F3 00053 */
uchar CNumCounter::CNumCounter_OnTimerTick(void* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x004270a0 END

// !FUNC 0x00427340 BEGIN
/* 427340-4273D4 00094 */
uchar CNumCounter::CNumCounter_ctor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00427340 END

// !FUNC 0x004273e0 BEGIN
/* 4273E0-4273E6 00006 */
uchar* CNumCounter::CNumCounter_GetTypeDescriptor() {
    return reinterpret_cast<uchar*>(&DAT_004b3a44);
}
// !FUNC 0x004273e0 END

// !FUNC 0x004273f0 BEGIN
/* 4273F0-4273F8 00008 */
uchar CNumCounter::CNumCounter_AdjustorThunk04_Dtor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x004273f0 END

// !FUNC 0x00427400 BEGIN
/* 427400-427408 00008 */
uchar CNumCounter::CNumCounter_AdjustorThunk10_Dtor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00427400 END

// !FUNC 0x00427410 BEGIN
/* 427410-427418 00008 */
uchar CNumCounter::CNumCounter_AdjustorThunk18_Dtor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00427410 END

// !FUNC 0x00427420 BEGIN
/* 427420-427428 00008 */
uchar CNumCounter::CNumCounter_AdjustorThunk68_Dtor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00427420 END

// !FUNC 0x00427430 BEGIN
/* 427430-4274A9 00079 */
void CNumCounter::CNumCounter_dtor(uchar param_1) { STUB_BODY(); }
// !FUNC 0x00427430 END

// !FUNC 0x00427740 BEGIN
/* 427740-4278BD 0017D */
void CNumCounter::CNumCounter_Render(uchar param_1) { STUB_BODY(); }
// !FUNC 0x00427740 END

// !FUNC 0x00427af0 BEGIN
/* 427AF0-427B0E 0001E */
void* CNumCounter::CNumCounter_vDtor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00427af0 END

