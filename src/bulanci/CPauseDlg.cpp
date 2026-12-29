#include "CPauseDlg.h"
#include "_Globals.h"

// !FUNC 0x0040ac20 BEGIN
/* 40AC20-40AC4D 0002D */
bool CPauseDlg::CDSView_OnKeyDown(uchar key, bool repeat) {
    if (!repeat && key == 27) {
        reinterpret_cast<_Globals*>(game)->CGame_NetSendKick_t0a(0);
        return true;
    }
    return CWindow::CDSView_OnKeyDown(key, repeat);
}
// !FUNC 0x0040ac20 END


// !FUNC 0x0040b2f0 BEGIN
/* 40B2F0-40B401 00111 */
uchar CPauseDlg::CPauseDlg_OnNotify(short param_1, uchar param_2, int param_3) { STUB_BODY(); return 0; }
// !FUNC 0x0040b2f0 END

// !FUNC 0x0040b410 BEGIN
/* 40B410-40B4A2 00092 */
void CPauseDlg::CDSApp_RouteSyntheticCloseEvent(ushort command, uint first, uint second) {
    switch (command) {
    case 0xea: reinterpret_cast<_Globals*>(game)->CGame_NetSendKick_t0a(1); return;
    case 0xeb: reinterpret_cast<_Globals*>(game)->CGame_NetSendKick_t0a(0); return;
    case 0xec: ShowSetup(); return;
    case 0x8003: parent->PostEvent(0x100, 0x80cd, 1, 0); break;
    case 0x8004:
    case 0x80cd: parent->PostEvent(0x100, command, 0, 0); break;
    }
    CDSView::CDSApp_RouteSyntheticCloseEvent(command, first, second);
}
// !FUNC 0x0040b410 END

// !FUNC 0x0040be10 BEGIN
/* 40BE10-40BE16 00006 */
ClassRegEntry* CPauseDlg::CPauseDlg_GetClassTable() {
    return reinterpret_cast<ClassRegEntry*>(&DAT_004b367c);
}
// !FUNC 0x0040be10 END

// !FUNC 0x0040f090 BEGIN
/* 40F090-40F11D 0008D */
CPauseDlg* CPauseDlg::Allocate() {
    return new CPauseDlg;
}
// !FUNC 0x0040f090 END

// !FUNC 0x00411df0 BEGIN
/* 411DF0-4120E6 002F6 */
void* CPauseDlg::CPauseDlg_Build(CGame* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00411df0 END

