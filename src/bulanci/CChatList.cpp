#include "CChatList.h"

// !FUNC 0x00405b10 BEGIN
/* 405B10-405B30 00020 */
uchar CChatList::CChatList_SetHorizontalExtent(uint param_1, uint param_2) { STUB_BODY(); return 0; }
// !FUNC 0x00405b10 END

// !FUNC 0x00405ea0 BEGIN
/* 405EA0-405FB2 00112 */
uchar CChatList::RecalculateHorizontalExtent(CScroller* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00405ea0 END

// !FUNC 0x0040d010 BEGIN
/* 40D010-40D089 00079 */
CChatList::CChatList(const ViewRect& area, int itemWidth, CGame* owner)
    : CListBox(area, itemWidth, NoSelection), game(owner) {
    EnableEvents(0x200);
}
// !FUNC 0x0040d010 END

// !FUNC 0x0040d090 BEGIN
/* 40D090-40D096 00006 */
char** CChatList::GetObjectClassTable() {
    return reinterpret_cast<char**>(&DAT_004b3668);
}
// !FUNC 0x0040d090 END

// !FUNC 0x0040d0b0 BEGIN
/* 40D0B0-40D35B 002AB */
uchar CChatList::CChatList_OnEvent(short param_1, int param_2, uint* param_3) { STUB_BODY(); return 0; }
// !FUNC 0x0040d0b0 END

// !FUNC 0x0040ff20 BEGIN
/* 40FF20-40FFC3 000A3 */
uint* CChatList::CChatList_Allocate() { STUB_BODY(); return 0; }
// !FUNC 0x0040ff20 END

