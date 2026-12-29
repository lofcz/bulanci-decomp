#include "CAnim.h"
#include "CExitDlg.h"

// !FUNC 0x0040b290 BEGIN
/* 40B290-40B2E4 00054 */
void CExitDlg::CDSApp_RouteSyntheticCloseEvent(ushort message, uint first, uint second) {
    if (message == 0x8004) {
        if (animation)
            animation->SetTimelineActive(0);
        parent->PostEvent(0x100, message, 0, 0);
    } else {
        CDSView::CDSApp_RouteSyntheticCloseEvent(message, first, second);
    }
}
// !FUNC 0x0040b290 END

// !FUNC 0x00411b50 BEGIN
/* 411B50-411DD3 00283 */
void* CExitDlg::CExitDlg_ctor(void* param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00411b50 END

// !FUNC 0x00411de0 BEGIN
/* 411DE0-411DE6 00006 */
char** CExitDlg::GetObjectClassTable() {
    return reinterpret_cast<char**>(&DAT_004b3654);
}
// !FUNC 0x00411de0 END
