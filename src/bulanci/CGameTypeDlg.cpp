#include "ViewRect.h"

// !PROLOGUE BEGIN
#include "CDSClassRegistry.h"
// !PROLOGUE END
#include "CDSImage.h"
#include "CGameTypeDlg.h"
#include "CDsString.h"
#include "CGame.h"
#include "CButton.h"
#include "CRadio.h"
#include "CStaticText.h"
#include "CDSStaticTexts.h"
#include "CNumEdit.h"

STATIC_ASSERT(sizeof(CRadio) == 0xa8);
STATIC_ASSERT(sizeof(CButton) == 0x98);
STATIC_ASSERT(sizeof(CStaticText) == 0x98);

static inline const wchar_t* DialogString(int index) {
    return gameTexts[index];
}

// !FUNC 0x0040aad0 BEGIN
/* 40AAD0-40AAF4 00024 */
void CGameTypeDlg::UpdateAcceptButton() {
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
            UpdateAcceptButton();
        }
        break;
    case 214:
        UpdateAcceptButton();
        break;
    }
    CDSView::CDSApp_BroadcastSyntheticEventToChildren(message, sender, data);
}
// !FUNC 0x0040ab00 END

// !FUNC 0x0040bc00 BEGIN
ClassRegEntry* CGameTypeDlg::GetObjectClassTable() {
    return &gameTypeDialogClass;
}
// !FUNC 0x0040bc00 END

// !FUNC 0x0040ee40 BEGIN
/* 40EE40-40EED0 00090 */
void* __cdecl CGameTypeDlg::CreateObject() {
    return new CGameTypeDlg;
}
// !FUNC 0x0040ee40 END

// !FUNC 0x0040d930 BEGIN
/* 40D930-40DF63 00633 */
CGameTypeDlg::CGameTypeDlg(const CGame* game)
    : CWindow(ViewRect(0, 0, 320, 218), true) {
    CDSView::options |= 0x4c;
    Attach(new CStaticText(CDSImage::Point(20, 20), DialogString(50), 2, 0x100ae));
    gameType = new CRadio(CDSImage::Point(40, 45));
    gameType->AddOption(DialogString(59), 0);
    gameType->AddOption(DialogString(60), 0);
    gameType->AddOption(DialogString(95), 0);
    Attach(gameType);
    CStaticText* heading = new CStaticText(CDSImage::Point(155, 20), DialogString(108), 2, 0x100ae);
    Attach(heading);
    secondary = new CRadio(CDSImage::Point(175, 45));
    secondary->AddOption(DialogString(109), 0);
    secondary->AddOption(DialogString(110), 0);
    Attach(secondary);
    if (!game->IsCommitted()) {
        heading->CDSView_DisableWidget();
        secondary->CDSView_DisableWidget();
    }
    secondary->Hide();
    heading->Hide();
    Attach(labels[0] = new CStaticText(CDSImage::Point(20, 118), DialogString(61), 1, 0x100ae));
    Attach(options[0] = new CNumEdit(ViewRect(230, 115, 288, 168), 3, 5, 999, 1));
    Attach(labels[1] = new CStaticText(CDSImage::Point(20, 118), DialogString(62), 1, 0x100ae));
    Attach(options[1] = new CNumEdit(ViewRect(230, 115, 288, 168), 4, 10, 9999, 1));
    Attach(labels[2] = new CStaticText(CDSImage::Point(20, 118), DialogString(94), 1, 0x100ae));
    Attach(options[2] = new CNumEdit(ViewRect(230, 115, 288, 168), 3, 5, 999, 1));
    Attach(accept = new CButton(CDSImage::Point(55, 168), DialogString(29), 0x8002, true, 20, 0));
    Attach(new CButton(CDSImage::Point(180, 168), DialogString(30), 0x8003, false, 20, 0));
}
// !FUNC 0x0040d930 END

// !FUNC 0x0047b770 BEGIN
ClassRegEntry gameTypeDialogClass(0x7f7, &windowClass, CGameTypeDlg::CreateObject);
// !FUNC 0x0047b770 END

// !FUNC 0x0047e0c0 BEGIN
// Compiler-generated cleanup for gameTypeDialogClass.
// !FUNC 0x0047e0c0 END
