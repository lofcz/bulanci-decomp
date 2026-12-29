#include "CPauseDlg.h"
#include "CBulanci.h"
#include "CGame.h"
#include "CStartGame2.h"
#include "CButton.h"
#include "CStaticText.h"
#include "ViewRect.h"
#include "CDSClassRegistry.h"
#include "CDSStaticTexts.h"
#include "CDSAudioBank.h"
#include "GameEvent.h"

// !FUNC 0x0047b920 BEGIN
ClassRegEntry pauseDlgClass(CPauseDlg::ClassId, &windowClass, CPauseDlg::CreateObject);
// !FUNC 0x0047b920 END

// !FUNC 0x0047e150 BEGIN
// !FUNC 0x0047e150 END

// !FUNC 0x0040ac20 BEGIN
bool CPauseDlg::CDSView_OnKeyDown(uchar key, bool systemKey) {
    if (!systemKey && key == VK_ESCAPE) {
        game->SetLocalMidGameStatus(false);
        return true;
    }
    return CWindow::CDSView_OnKeyDown(key, systemKey);
}
// !FUNC 0x0040ac20 END

// !FUNC 0x0040ac50 BEGIN
void CPauseDlg::ShowSetup() {
    const uchar wasPaused = game->GetPlayerMidGameStatus(game->LocalSlot());
    if (!wasPaused)
        game->SetLocalMidGameStatus(true);
    static_cast<CBulanci*>(dsApp)->ShowSetupDialog(this);
    if (!wasPaused)
        game->SetLocalMidGameStatus(false);
}
// !FUNC 0x0040ac50 END

// !FUNC 0x0040b2f0 BEGIN
void CPauseDlg::OnEvent(ushort message, uint slot, uint paused) {
    if (message == GameEvent::PauseState) {
        if (static_cast<uchar>(slot) == game->LocalSlot()) {
            bool wasVisible = false;
            if (IsVisible())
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

        int pausedPlayers = 0;
        uchar remaining = game->SlotCount();
        while (remaining) {
            if (game->GetPlayerMidGameStatus(--remaining))
                ++pausedPlayers;
        }
        if (paused) {
            if (pausedPlayers == 1)
                parent->PostEvent(CDSEventRecord::Command, GameEvent::ShowPauseDialog, 0, 0);
        } else if (pausedPlayers == 0) {
            PostEvent(CDSEventRecord::Command, GameEvent::ResumeGame, 0, 0);
        }
    } else {
        CDSView::OnEvent(message, slot, paused);
    }
}
// !FUNC 0x0040b2f0 END

// !FUNC 0x0040b410 BEGIN
void CPauseDlg::CDSApp_RouteSyntheticCloseEvent(ushort command, uint first, uint second) {
    switch (command) {
    case GameEvent::Pause:
        game->SetLocalMidGameStatus(true);
        return;
    case GameEvent::Resume:
        game->SetLocalMidGameStatus(false);
        return;
    case GameEvent::Setup:
        ShowSetup();
        return;
    case CDSEventRecord::Cancel:
        parent->PostEvent(CDSEventRecord::Command, GameEvent::AbortRound, 1, 0);
        break;
    case CDSEventRecord::Quit:
    case GameEvent::AbortRound:
        parent->PostEvent(CDSEventRecord::Command, command, 0, 0);
        break;
    }
    CDSView::CDSApp_RouteSyntheticCloseEvent(command, first, second);
}
// !FUNC 0x0040b410 END

// !FUNC 0x0040be10 BEGIN
ClassRegEntry* CPauseDlg::GetObjectClassTable() {
    return &pauseDlgClass;
}
// !FUNC 0x0040be10 END

// !FUNC 0x0040f090 BEGIN
void* CPauseDlg::CreateObject() {
    return new CPauseDlg;
}
// !FUNC 0x0040f090 END

// !FUNC 0x00411df0 BEGIN
CPauseDlg::CPauseDlg(CGame* currentGame)
    : CWindow(ViewRect(0, 0, DialogWidth, DialogHeight), true), game(currentGame) {
    CDSView_AddChild(new CStaticText(ViewRect(0, 12, DialogWidth, 35), gameTexts[GameText::GamePaused], 2,
                                    CStaticText::TextStyle::Center | CStaticText::TextStyle::Middle,
                                    CStaticText::ButtonFont), NULL);
    if (game->HasNetwork()) {
        bounds.bottom += ChatHeight;
        CStartGame2::BuildLobbyChatPanel(this, game, 15, 40);
    }

    const int top = bounds.bottom - 40;
    const int sound = CDSAudioBank::IconClickSample;
    pauseButton = new CButton(IDSImage::Point(15, top), gameTexts[GameText::Pause],
                              GameEvent::Pause, true, sound, NULL);
    CDSView_AddChild(pauseButton, NULL);
    resumeButton = new CButton(IDSImage::Point(15, top), gameTexts[GameText::Resume],
                               GameEvent::Resume, true, sound, NULL);
    CDSView_AddChild(resumeButton, NULL);
    resumeButton->Hide();
    CDSView_AddChild(new CButton(IDSImage::Point(112, top), gameTexts[GameText::Settings],
                                GameEvent::Setup, false, sound, NULL), NULL);
    CDSView_AddChild(new CButton(IDSImage::Point(209, top), gameTexts[GameText::EndGame],
                                CDSEventRecord::Cancel, false, sound, NULL), NULL);
    pauseButton->AcquireKeyboardFocus();
    EnableOptions(PauseOptions);
    Hide();
}
// !FUNC 0x00411df0 END

