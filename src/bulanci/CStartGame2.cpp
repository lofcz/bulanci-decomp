#include "CStartDialogs.h"
#include "CColorSwitch.h"
#include "CChatList.h"
#include "CChatEdit.h"
#include "CGameTypeDlg.h"
#include "CKeybShow.h"
#include "CBulanci.h"
#include "CColorSet.h"
#include "CLevelList.h"
#include "CButton.h"
#include "CEdit.h"
#include "CStaticText.h"
#include "CGame.h"
#include "CMsgDialog.h"
#include "CDSClassRegistry.h"
#include "CDSStaticTexts.h"

#include "CBulAnim.h"
#include "CDSFlxFile.h"
#include "CBitmap.h"
#include <stdlib.h>

static const uint gameModeMessages[CBulanciConfigStore::GameTypeCount] = {
    GameText::HitLimitRule, GameText::TimeLimitRule, GameText::LifeLimitRule
};
static const uint playerSequences[GameDirection::Count] = { 0x100b4, 0x100b5, 0x100b6, 0x100b7 };
static const ushort localCommands[] = {
    GameEvent::FirstPlayerKeys, GameEvent::SecondPlayerKeys, GameEvent::ThirdPlayerKeys
};

// !FUNC 0x0047b680 BEGIN
ClassRegEntry startGame2Class(CStartGame2::ClassId, &windowClass, CStartGame2::CreateObject);
// !FUNC 0x0047b680 END

// !FUNC 0x0047e070 BEGIN
// !FUNC 0x0047e070 END

// !FUNC 0x0047b6b0 BEGIN
CDSInterfaceLink startGame2Updated(&startGame2Class, &updatedInterface,
    CastClassInterface<CStartGame2, IDSUpdated>);
// !FUNC 0x0047b6b0 END

// !FUNC 0x0047e080 BEGIN
// !FUNC 0x0047e080 END

// !FUNC 0x0040baa0 BEGIN
CStartGame2::CStartGame2() {}
// !FUNC 0x0040baa0 END

// !FUNC 0x0040bb40 BEGIN
ClassRegEntry* CStartGame2::GetObjectClassTable() {
    return &startGame2Class;
}
// !FUNC 0x0040bb40 END

// !FUNC 0x0040bb50 BEGIN
// !FUNC 0x0040bb50 END

// !FUNC 0x0040bb60 BEGIN
// !FUNC 0x0040bb60 END

// !FUNC 0x0040bb70 BEGIN
// !FUNC 0x0040bb70 END

// !FUNC 0x0040bb80 BEGIN
// !FUNC 0x0040bb80 END

// !FUNC 0x0040bb90 BEGIN
// !FUNC 0x0040bb90 END

// !FUNC 0x0040d520 BEGIN
void CStartGame2::OnTimer(uint) {
    if (!startPrompt)
        return;
    if (duplicateSerialPending) {
        startPrompt->SetLabel(L"Cannot start the game - duplicated serial numbers !");
        duplicateSerialPending = false;
    }
    if (startPrompt->IsVisible())
        startPrompt->Hide();
    else
        startPrompt->Show();
}
// !FUNC 0x0040d520 END

// !FUNC 0x0040d570 BEGIN
void CStartGame2::UpdateGamemodeCaption() {
    uint limit;
    uchar mode = game->GetModeAndScoreLimit(limit);
    CDsString text;
    const wchar_t* format = gameTexts[gameModeMessages[mode]];
    text.Format(format, limit);
    if (!gameTypeCaption) {
        gameTypeCaption = new CStaticText(CDSImage::Point(121, 212), text, 2, CStaticText::DefaultFont);
        AddChild(gameTypeCaption);
    } else {
        gameTypeCaption->SetLabel(text);
    }
}
// !FUNC 0x0040d570 END

// !FUNC 0x0040d6b0 BEGIN
void CStartGame2::OnEvent(ushort message, uint first, uint second) {
    switch (message) {
    case GameEvent::PlayerColor:
        colors[first]->SetColorIndex(game->GetPlayerColor(uchar(first)));
        return;
    case GameEvent::PlayerName:
        playerNames[first]->SetText(game->GetPlayerName(uchar(first)), true);
        return;
    case GameEvent::GameType:
        UpdateGamemodeCaption();
        return;
    case GameEvent::Level:
        levels->SelectLevel(game->level);
        return;
    case GameEvent::Progress:
        if (first == GamePeer::LoadingLevel) {
            startButton->CDSView_EnableWidget();
            Scheduler_ResumeSlot(PromptTimer, EventSlot::Now);
        }
        break;
    case GameEvent::Chat:
        SendEvent(CDSEventRecord::Broadcast, GameEvent::Chat, first, second);
        break;
    }
    CDSView::OnEvent(message, first, second);
}
// !FUNC 0x0040d6b0 END

// !FUNC 0x0040d7e0 BEGIN
void CStartGame2::CDSApp_BroadcastSyntheticEventToChildren(ushort message, uint first, uint second) {
    switch (message) {
    case GameEvent::SelectionChanged:
        if (reinterpret_cast<CLevelList*>(first) == levels && levels->SelectionCount() == 1) {
            CBulanciConfigStore::Level* level = levels->SelectedLevel();
            game->SetSelectedLevel(level->name, this);
        }
        break;
    case GameEvent::ColorSelected:
        game->SetPlayerColor(uchar(first), uchar(first >> 8), this);
        break;
    case GameEvent::TextChanged: {
        CEdit* editor = reinterpret_cast<CEdit*>(first);
        uchar count = game->PlayerCount();
        for (uchar i = 0; i < count; ++i) {
            if (playerNames[i] == editor) {
                game->SetPlayerName(i, editor->Text(), this);
                break;
            }
        }
        break;
    }
    }
    CDSView::CDSApp_BroadcastSyntheticEventToChildren(message, first, second);
}
// !FUNC 0x0040d7e0 END

// !FUNC 0x0040e760 BEGIN
// !FUNC 0x0040e760 END

// !FUNC 0x0040e770 BEGIN
// !FUNC 0x0040e770 END

// !FUNC 0x0040ed90 BEGIN
// !FUNC 0x0040ed90 END

// !FUNC 0x0040f610 BEGIN
bool CStartGame2::CanLoseFocus(int reason) {
    if (ushort(reason) == CDSEventRecord::Accept) {
        uchar slot = game->FirstLocalPlayer();
        uchar end = slot + game->LocalPlayerCount();
        while (slot < end) {
            CDsString name = game->GetPlayerName(slot);
            for (uchar other = game->PlayerCount(); other; ) {
                --other;
                if (slot == other)
                    continue;
                const CDsString& candidate = game->GetPlayerName(other);
                if (candidate.Compare(name) == 0) {
                    CDsString message;
                    const wchar_t* format = gameTexts[GameText::NameInUse];
                    message.Format(format, name.Data());
                    if (CMsgDialog::ShowModal(message) == CDSEventRecord::Quit)
                        PostEvent(CDSEventRecord::Command, CDSEventRecord::Quit, 0, 0);
                    playerNames[slot]->AcquireKeyboardFocus();
                    return false;
                }
            }
            ++slot;
        }
    }
    return true;
}
// !FUNC 0x0040f610 END

// !FUNC 0x0040fc20 BEGIN
void CStartGame2::CDSApp_RouteSyntheticCloseEvent(ushort message, uint first, uint second) {
    uchar index;
    switch (message) {
    case GameEvent::FirstPlayerKeys: index = 0; break;
    case GameEvent::SecondPlayerKeys: index = 1; break;
    case GameEvent::ThirdPlayerKeys: index = 2; break;
    case GameEvent::EditGameType: {
        CGameTypeDlg settings(game);
        CGame::RoundSettings values = game->round;
        settings.CDSView::LoadViewData(&values);
        switch (settings.CDSView_DoModal(this)) {
        case CDSEventRecord::Quit:
            EndModal(CDSEventRecord::Quit);
            break;
        case CDSEventRecord::Accept:
            settings.CDSView::SaveViewData(&values);
            game->SetGameType(values.gameType, values.scoreLimits[values.gameType], 0);
            if (game->SupportsWeaponMode())
                game->SetGameOption(values.weaponMode, 0);
            break;
        }
        return;
    }
    case GameEvent::Setup:
        static_cast<CBulanci*>(dsApp)->ShowSetupDialog(this);
        return;
    default:
        CDSView::CDSApp_RouteSyntheticCloseEvent(message, first, second);
        return;
    }

    CKeybShow keyboard(game->CGame_GetControlBindingTable(game->FirstLocalPlayer() + index));
    if (keyboard.CDSView_DoModal(this) == CDSEventRecord::Quit)
        EndModal(CDSEventRecord::Quit);
}
// !FUNC 0x0040fc20 END

// !FUNC 0x004104f0 BEGIN
CStartGame2::CStartGame2(CGame* owner)
    : CWindow(ViewRect(230, 50, 760, 560), false), game(owner), gameTypeCaption(0) {
    uchar count = owner->PlayerCount();
    uchar firstLocal = owner->FirstLocalPlayer();
    uchar localCount = owner->LocalPlayerCount();
    EnableOptions(ValidateOnExit);
    IDSStorage* resources = dsApp->resources;
    uint palette[256];
    for (int i = 0; i < 256; ++i)
        palette[i] = 0xffffffff;

    typedef CDSImage::Point Point;
    for (uchar slot = 0; slot < count; ++slot) {
        int avatarX = 44 + slot * 130;
        int x = avatarX - 10;
        bool local = slot >= firstLocal && slot < firstLocal + localCount;
        colors[slot] = new CColorSet(x - 3, 10, slot);
        if (!local)
            colors[slot]->CDSView_DisableWidget();
        AddChild(colors[slot]);

        CDSImage::RasterRef background(resources->GetResource(PlayerBackdrop, NULL));
        background->opacity = 128;
        AddChild(new CBitmap(x, 53, background));
        CBulAnim* anim = new CBulAnim(avatarX, 68, slot);
        AddChild(anim);
        for (int i = 0; i < GameDirection::Count; ++i) {
            CDSStreamReference<IDSVideoSource> sequence(
                resources->GetResource(playerSequences[i], NULL), videoSourceInterface);
            anim->BindSequence(sequence);
        }
        CGame::BuildTeamPaletteLut(palette, owner->GetPlayerColor(slot));
        anim->SetTrack(rand() * GameDirection::Count / (RAND_MAX + 1), IDSAnim::PlayOnShow, palette);

        playerNames[slot] = new CEdit(ViewRect(x - 12, 138, x + 88, 150), 40, 1,
                                      CDSFont::TextStyle::Center, CStaticText::DefaultFont);
        if (!local)
            playerNames[slot]->CDSView_DisableWidget();
        AddChild(playerNames[slot]);
        if (local)
            AddChild(new CButton(Point(x - 3, 170), gameTexts[GameText::Controls],
                                  localCommands[slot - firstLocal], false, CDSAudioBank::IconClickSample, NULL));
    }
    if (game->IsHost() && count > 1)
        AddChild(new CButton(Point(31, 208), gameTexts[GameText::GameType],
                             GameEvent::EditGameType, false, CDSAudioBank::IconClickSample, NULL));
    else
        AddChild(new CStaticText(Point(20, 210), gameTexts[GameText::GameTypeLabel], 2, CStaticText::ButtonFont));
    AddChild(new CButton(Point(400, 210), gameTexts[GameText::Settings],
                         GameEvent::Setup, false, CDSAudioBank::IconClickSample, NULL));
    AddChild(new CStaticText(Point(20, 244), gameTexts[GameText::Levels], 2, CStaticText::ButtonFont));

    levels = new CLevelList;
    int levelCount = game->levelNames.count;
    for (int i = 0; i < levelCount; ++i)
        levels->AddLevel(game->GetLevel(i));
    AddChild(levels);
    if (!game->IsHost())
        levels->CDSView_DisableWidget();
    BuildLobbyChatPanel(this, game, 240, 244);

    startButton = new CButton(Point(40, 466), gameTexts[GameText::Start],
                              CDSEventRecord::Accept, true, CButton::Silent, NULL);
    AddChild(startButton);
    startPrompt = NULL;
    if (!game->IsHost()) {
        startButton->CDSView_DisableWidget();
        startPrompt = new CStaticText(Point(40, 495), gameTexts[GameText::StartPrompt], 2, CStaticText::DefaultFont);
        AddChild(startPrompt);
        startPrompt->Hide();
        Scheduler_RegisterEventSlot(PromptTimer, PromptBlinkMs,
                                    EventSlot::Suspended | EventSlot::TrackTime | EventSlot::Repeat);
    }
    AddChild(new CButton(Point(140, 466), gameTexts[GameText::Cancel],
                         CDSEventRecord::Cancel, false, CDSAudioBank::IconClickSample, NULL));
    reservedSerialFlag = false;
    duplicateSerialPending = false;
}
// !FUNC 0x004104f0 END

// !FUNC 0x0040ed20 BEGIN
void* CStartGame2::CreateObject() {
    return new CStartGame2;
}
// !FUNC 0x0040ed20 END

// !FUNC 0x004102d0 BEGIN
void CStartGame2::BuildLobbyChatPanel(CDSView* parent, CGame* game, int x, int y) {
    if (!game->HasNetwork())
        return;

    int right = x + 270;
    CColorSwitch* selector = NULL;
    if (game->LocalPlayerCount() > 1) {
        selector = new CColorSwitch(0, 0, game);
        parent->CDSView_AddChild(selector, 0);
        int width = selector->GetBounds().GetSize().width;
        selector->SetPosition(right - width, y + 178);
        right -= width + 3;
    }
    parent->CDSView_AddChild(new CStaticText(CDSImage::Point(x, y), gameTexts[GameText::Chat],
                                             2, CStaticText::ButtonFont), NULL);
    RECT area;
    CChatList* list = new CChatList(CDSRect::Set(area, x + 10, y + 26, x + 270, y + 166), 290, game);
    parent->CDSView_AddChild(list, 0);
    parent->CDSView_AddChild(new CChatEdit(CDSRect::Set(area, x + 10, y + 174, right, y + 206),
                                          selector, list, game), NULL);
}
// !FUNC 0x004102d0 END
