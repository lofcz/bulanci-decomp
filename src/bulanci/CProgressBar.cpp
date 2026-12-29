#include "CProgressBar.h"

// !FUNC 0x0040ab90 BEGIN
/* 40AB90-40ABB5 00025 */
void CProgressBar::StoreAndInvalidate(uint value, uint maximum) {
    total = maximum;
    current = value;
    Invalidate(0, false);
}
// !FUNC 0x0040ab90 END

// !FUNC 0x0040ad80 BEGIN
/* 40AD80-40AD86 00006 */
char** CProgressBar::GetObjectClassTable() {
    return reinterpret_cast<char**>(&DAT_004b3604);
}
// !FUNC 0x0040ad80 END

// !FUNC 0x0040b1f0 BEGIN
/* 40B1F0-40B28E 0009E */
void CProgressBar::Render() { STUB_BODY(); }
// !FUNC 0x0040b1f0 END

// !FUNC 0x0040bd50 BEGIN
/* 40BD50-40BDC1 00071 */
CProgressBar* CProgressBar::CProgressBar_Allocate() {
    return new CProgressBar;
}
// !FUNC 0x0040bd50 END

// !FUNC 0x0040df70 BEGIN
/* 40DF70-40DFA6 00036 */
CProgressBar::CProgressBar(ViewRect area)
    : CDSView(reinterpret_cast<const RECT&>(area)) {
    current = 0;
    total = 0;
}
// !FUNC 0x0040df70 END

