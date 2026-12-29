#include "CSpells.h"

// !FUNC 0x00426da0 BEGIN
/* 426DA0-426E0F 0006F */
void CSpells::OnEvent(ushort message, uint value, uint extra) {
    switch (message) {
    case 0xee:
        if (static_cast<uchar>(value) == player) {
            spellMask |= 1u << (value >> 8);
            Invalidate(0, false);
        }
        break;
    case 0xef:
        if (static_cast<uchar>(value) == player) {
            spellMask &= ~(1u << (value >> 8));
            Invalidate(0, false);
        }
        break;
    default:
        CDSView::OnEvent(message, value, extra);
    }
}
// !FUNC 0x00426da0 END

// !FUNC 0x004274b0 BEGIN
/* 4274B0-4274B6 00006 */
char** CSpells::GetObjectClassTable() {
    return reinterpret_cast<char**>(&DAT_004b3a30);
}
// !FUNC 0x004274b0 END

// !FUNC 0x004278c0 BEGIN
/* 4278C0-4279EC 0012C */
void CSpells::Draw(void* param_1) { STUB_BODY(); }
// !FUNC 0x004278c0 END

// !FUNC 0x00427b10 BEGIN
/* 427B10-427B92 00082 */
uint* CSpells::CSpells_Allocate() { STUB_BODY(); return 0; }
// !FUNC 0x00427b10 END

// !FUNC 0x00426d70 BEGIN
/* 426D70-426D99 00029 */
void CSpells::CSpells_SetAmmoEmptyAndInvalidate(uchar param_1, uchar param_2) { STUB_BODY(); }
// !FUNC 0x00426d70 END

// !FUNC 0x00427d40 BEGIN
/* 427D40-427E30 000F0 */
void* CSpells::CSpells_ctor(int param_1, int param_2) { STUB_BODY(); return 0; }
// !FUNC 0x00427d40 END

