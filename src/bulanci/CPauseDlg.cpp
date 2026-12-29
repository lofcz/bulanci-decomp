#include "CPauseDlg.h"
#include "CBulanci.h"
#include "CGame.h"
#include "CStartGame2.h"
#include "CButton.h"
#include "CStaticText.h"
#include "ViewRect.h"
#include "CDSClassRegistry.h"

static inline const wchar_t* PauseLabel(int index) {
    return PTR_PTR_004afbbc[index];
}

// !FUNC 0x0047b920 BEGIN
ClassRegEntry pauseDlgClass(0x808, reinterpret_cast<ClassRegEntry*>(&DAT_004b335c), CPauseDlg::CreateObject);
// !FUNC 0x0047b920 END

// !FUNC 0x0047e150 BEGIN
// VC8 generates the cleanup for pauseDlgClass.
// !FUNC 0x0047e150 END

// !FUNC 0x0040ac20 BEGIN
/* 40AC20-40AC4D 0002D */
bool CPauseDlg::CDSView_OnKeyDown(uchar key, bool repeat) {
    if (!repeat && key == 27) {
        game->SetLocalMidGameStatus(0);
        return true;
    }
    return CWindow::CDSView_OnKeyDown(key, repeat);
}
// !FUNC 0x0040ac20 END

// !FUNC 0x0040ac50 BEGIN
/* 40AC50-40AC9A 0004A */
void CPauseDlg::ShowSetup() {
    uchar slot = game->localSlot;
    uchar paused = game->GetPlayerMidGameStatus(slot);
    if (!paused)
        game->SetLocalMidGameStatus(1);
    static_cast<CBulanci*>(DAT_004b3b88)->ShowSetupDialog(this);
    if (!paused)
        game->SetLocalMidGameStatus(0);
}
// !FUNC 0x0040ac50 END

// !FUNC 0x0040b2f0 BEGIN
/* 40B2F0-40B401 00111 */
void CPauseDlg::OnEvent(ushort message, uint slot, uint paused) {
    if (message == 0xe9) {
        if (static_cast<uchar>(slot) == game->localSlot) {
            bool wasVisible = false;
            if (viewFlags & Visible)
                wasVisible = true;
            else
                Show();
            if (paused) {
                pauseButton->Hide();
                resumeButton->Show();
                if (pauseButton->GetFlags() & Focused)
                    resumeButton->AcquireKeyboardFocus();
            } else {
                pauseButton->Show();
                resumeButton->Hide();
                if (resumeButton->GetFlags() & Focused)
                    pauseButton->AcquireKeyboardFocus();
            }
            if (!wasVisible)
                Hide();
        }
        int count = 0;
        uchar i = game->slotCount;
        while (i) {
            if (game->GetPlayerMidGameStatus(--i))
                ++count;
        }
        if (paused) {
            if (count == 1)
                parent->PostEvent(0x100, 0xed, 0, 0);
        } else if (count == 0) {
            PostEvent(0x100, 0x80ca, 0, 0);
        }
    } else {
        CDSView::OnEvent(message, slot, paused);
    }
}
// !FUNC 0x0040b2f0 END

// !FUNC 0x0040b410 BEGIN
/* 40B410-40B4A2 00092 */
void CPauseDlg::CDSApp_RouteSyntheticCloseEvent(ushort command, uint first, uint second) {
    switch (command) {
    case 0xea: game->SetLocalMidGameStatus(1); return;
    case 0xeb: game->SetLocalMidGameStatus(0); return;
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
char** CPauseDlg::GetObjectClassTable() {
    return reinterpret_cast<char**>(&pauseDlgClass);
}
// !FUNC 0x0040be10 END

// !FUNC 0x0040f090 BEGIN
/* 40F090-40F11D 0008D */
void* CPauseDlg::CreateObject() {
    return new CPauseDlg;
}
// !FUNC 0x0040f090 END

// !FUNC 0x00411df0 BEGIN
/* 411DF0-4120E6 002F6 */
CPauseDlg::CPauseDlg(CGame* currentGame) : CWindow(ViewRect(0, 0, 306, 90), true) {
    game = currentGame;
    CDSView_AddChild(new CStaticText(ViewRect(0, 12, 306, 35), PauseLabel(84), 2, 5, 0x100ae), 0);
    if (game->network) {
        bounds.bottom += 200;
        CStartGame2::BuildLobbyChatPanel(this, game, 15, 40);
    }

    int top = bounds.bottom - 40;
    pauseButton = new CButton(CDSImage::Point(15, top), PauseLabel(85), 0xea, true, 20, 0);
    CDSView_AddChild(pauseButton, 0);
    resumeButton = new CButton(CDSImage::Point(15, top), PauseLabel(86), 0xeb, true, 20, 0);
    CDSView_AddChild(resumeButton, 0);
    resumeButton->Hide();
    CDSView_AddChild(new CButton(CDSImage::Point(112, top), PauseLabel(87), 0xec, false, 20, 0), 0);
    CDSView_AddChild(new CButton(CDSImage::Point(209, top), PauseLabel(83), 0x8003, false, 20, 0), 0);
    pauseButton->AcquireKeyboardFocus();
    options |= 0x2c;
    Hide();
}
// !FUNC 0x00411df0 END

