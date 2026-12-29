#include "CPauseDlg.h"
#include "_Globals.h"

// !FUNC 0x0040ac20 BEGIN
/* 40AC20-40AC4D 0002D */
uchar CPauseDlg::OnKeyDown(char key, char repeat) {
    if (!repeat && key == 27) {
        reinterpret_cast<_Globals*>(game)->CGame_NetSendKick_t0a(0);
        return 1;
    }
    return CWindow_OnKeyDownTabEscEnter(key, repeat);
}
// !FUNC 0x0040ac20 END


// !FUNC 0x0040b2f0 BEGIN
/* 40B2F0-40B401 00111 */
uchar CPauseDlg::CPauseDlg_OnNotify(short param_1, uchar param_2, int param_3) { STUB_BODY(); return 0; }
// !FUNC 0x0040b2f0 END

// !FUNC 0x0040b410 BEGIN
/* 40B410-40B4A2 00092 */
void CPauseDlg::CPauseDlg_OnCommand(ushort param_1) { STUB_BODY(); }
// !FUNC 0x0040b410 END

// !FUNC 0x0040be10 BEGIN
/* 40BE10-40BE16 00006 */
ClassRegEntry* CPauseDlg::CPauseDlg_GetClassTable() {
    return reinterpret_cast<ClassRegEntry*>(&DAT_004b367c);
}
// !FUNC 0x0040be10 END

// !FUNC 0x0040f090 BEGIN
/* 40F090-40F11D 0008D */
uint* CPauseDlg::CPauseDlg_Allocate() { STUB_BODY(); return 0; }
// !FUNC 0x0040f090 END

// !FUNC 0x00411df0 BEGIN
/* 411DF0-4120E6 002F6 */
void* CPauseDlg::CPauseDlg_Build(CGame* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00411df0 END

