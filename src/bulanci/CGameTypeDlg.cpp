#include "CGameTypeDlg.h"

// !FUNC 0x0040aad0 BEGIN
/* 40AAD0-40AAF4 00024 */
void CGameTypeDlg::CGameTypeDlg_RefreshFocusOrEnable() {
    if (CanLoseFocus(0x8002))
        accept->CDSView_EnableWidget();
    else
        accept->CDSView_DisableWidget();
}
// !FUNC 0x0040aad0 END

// !FUNC 0x0040ab00 BEGIN
/* 40AB00-40AB82 00082 */
void CGameTypeDlg::CDSApp_BroadcastSyntheticEventToChildren(ushort message, uint sender, uint data) {
    switch (message) {
    case 206:
        if (reinterpret_cast<uint>(gameType) == sender) {
            for (int i = 0; i < 3; ++i) {
                labels[i]->Hide();
                options[i]->Hide();
            }
            int selected = reinterpret_cast<CRadio*>(sender)->GetSelected();
            labels[selected]->Show();
            options[selected]->Show();
            CGameTypeDlg_RefreshFocusOrEnable();
        }
        break;
    case 214:
        CGameTypeDlg_RefreshFocusOrEnable();
        break;
    }
    CDSView::CDSApp_BroadcastSyntheticEventToChildren(message, sender, data);
}
// !FUNC 0x0040ab00 END

// !FUNC 0x0040bc00 BEGIN
char** CGameTypeDlg::GetObjectClassTable() {
    return reinterpret_cast<char**>(&DAT_004b35c8);
}
// !FUNC 0x0040bc00 END

// !FUNC 0x0040ee40 BEGIN
/* 40EE40-40EED0 00090 */
CGameTypeDlg* CGameTypeDlg::CreateObject() {
    return new CGameTypeDlg;
}
// !FUNC 0x0040ee40 END

// !FUNC 0x0040d930 BEGIN
/* 40D930-40DF63 00633 */
uchar CGameTypeDlg::CGameTypeDlg_BuildUi(int param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0040d930 END

