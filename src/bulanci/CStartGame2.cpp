#include "CGame.h"
#include "CStartDialogs.h"
#include "DialogLayout.h"
#include "GameResource.h"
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
#include "CMsgDialog.h"
#include "CDSClassRegistry.h"
#include "CDSStaticTexts.h"
#include "CBulAnim.h"
#include "IDSVideoSource.h"
#include "CBitmap.h"
#include "DSRandom.h"

static GameText::Id gameModeMessages[CBulanciConfigStore::GameTypeCount] = {
    GameText::HitLimitRule, GameText::TimeLimitRule, GameText::LifeLimitRule
};
static const uint playerSequences[GameResource::TracksPerPlace] = {
    GameResource::FirstPlaceA, GameResource::FirstPlaceB, GameResource::FirstPlaceC, GameResource::FirstPlaceD
};
static ushort localCommands[CBulanciConfigStore::MaxLocalPlayers] = {
    GameEvent::FirstPlayerKeys, GameEvent::SecondPlayerKeys, GameEvent::ThirdPlayerKeys
};

ClassRegEntry CStartGame2::classInfo(ClassId, &CWindow::classInfo, CreateObject);

CDSInterfaceLink CStartGame2::updatedLink(&classInfo, &IDSUpdated::interfaceInfo,
    CastClassInterface<CStartGame2, IDSUpdated>);

CStartGame2::CStartGame2() {}

ClassRegEntry* CStartGame2::GetObjectClassTable() {
    return &classInfo;
}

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

void CStartGame2::UpdateGamemodeCaption() {
    uint limit;
    CBulanciConfigStore::GameType mode = game->GetModeAndScoreLimit(limit);
    CDsString text;
    const wchar_t* format = gameTexts[gameModeMessages[mode]];
    text.Format(format, limit);
    if (!gameTypeCaption) {
        gameTypeCaption = new CStaticText(CDSImage::Point(121, 212), text, 2, GameResource::DefaultFont);
        AddChild(gameTypeCaption);
    } else {
        gameTypeCaption->SetLabel(text);
    }
}

void CStartGame2::OnEvent(ushort message, uint first, uint second) {
    switch (message) {
    case GameEvent::PlayerColor:
        colors[first]->SetColorIndex(game->GetPlayerColor(static_cast<uchar>(first)));
        return;
    case GameEvent::PlayerName:
        playerNames[first]->SetText(game->GetPlayerName(static_cast<uchar>(first)), true);
        return;
    case GameEvent::GameType:
        UpdateGamemodeCaption();
        return;
    case GameEvent::Level:
        levels->SelectLevel(game->LevelGuid());
        return;
    case GameEvent::Progress:
        if (first == GamePeer::LoadingLevel) {
            startButton->Enable();
            ResumeSlot(PromptTimer, EventSlot::Now);
        }
        break;
    case GameEvent::Chat:
        SendEvent(CDSEventRecord::Broadcast, GameEvent::Chat, first, second);
        break;
    }
    CDSView::OnEvent(message, first, second);
}

void CStartGame2::OnBroadcast(ushort message, uint first, uint second) {
    switch (message) {
    case GameEvent::SelectionChanged:
        if (EventSender(first) == levels && levels->SelectionCount() == 1) {
            CBulanciConfigStore::Level* level = levels->SelectedLevel();
            game->SetSelectedLevel(level->guid, this);
        }
        break;
    case GameEvent::ColorSelected:
        game->SetPlayerColor(GameEvent::SelectedPlayer(first), GameEvent::SelectedColor(first), this);
        break;
    case GameEvent::TextChanged: {
        CEdit* editor = static_cast<CEdit*>(EventSender(first));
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
    CDSView::OnBroadcast(message, first, second);
}

bool CStartGame2::CanLoseFocus(int reason) {
    if (static_cast<ushort>(reason) == CDSEventRecord::Accept) {
        uchar slot = game->FirstLocalPlayer();
        uchar end = slot + game->LocalPlayerCount();
        while (slot < end) {
            CDsString name = game->GetPlayerName(slot);
            for (uchar other = game->PlayerCount(); other;) {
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

void CStartGame2::OnCommand(ushort message, uint first, uint second) {
    uchar index;
    switch (message) {
    case GameEvent::FirstPlayerKeys:
        index = 0;
        break;
    case GameEvent::SecondPlayerKeys:
        index = 1;
        break;
    case GameEvent::ThirdPlayerKeys:
        index = 2;
        break;
    case GameEvent::EditGameType: {
        CGameTypeDlg settings(game);
        CBulanciConfigStore::RoundSettings values = game->GetRoundSettings();
        settings.CDSView::LoadViewData(&values);
        switch (settings.DoModal(this)) {
        case CDSEventRecord::Quit:
            EndModal(CDSEventRecord::Quit);
            break;
        case CDSEventRecord::Accept:
            settings.CDSView::SaveViewData(&values);
            game->SetGameType(values.gameType, values.scoreLimits[values.gameType], NULL);
            if (game->SupportsWeaponMode())
                game->SetWeaponMode(values.weaponMode, NULL);
            break;
        }
        return;
    }
    case GameEvent::Setup:
        CBulanci::GetApp()->ShowSetupDialog(this);
        return;
    default:
        CDSView::OnCommand(message, first, second);
        return;
    }

    CKeybShow keyboard(game->GetPlayerKeys(game->FirstLocalPlayer() + index));
    if (keyboard.DoModal(this) == CDSEventRecord::Quit)
        EndModal(CDSEventRecord::Quit);
}

CStartGame2::CStartGame2(CGame* owner)
    : CWindow(ViewRect(PanelLeft, PanelTop, DialogLayout::LobbyRight, DialogLayout::LobbyBottom), false),
      game(owner), gameTypeCaption(NULL) {
    using namespace DialogLayout;
    const uchar count = owner->PlayerCount();
    const uchar firstLocal = owner->FirstLocalPlayer();
    const uchar localCount = owner->LocalPlayerCount();
    EnableOptions(ValidateOnExit);
    IDSStorage* resources = dsApp->resources;
    uint palette[CDSRasterBlit::MaxPaletteEntries];
    CGame::ClearTeamPalette(palette);

    typedef CDSImage::Point Point;
    enum { FirstAvatarX = 44, AvatarInset = 10, ControlOutset = 3, BackdropOpacity = 128 };
    const int firstControlX = FirstAvatarX - AvatarInset - ControlOutset;
    for (uchar slot = 0; slot < count; ++slot) {
        const int avatarX = FirstAvatarX + slot * PlayerSpacing;
        const int backdropX = avatarX - AvatarInset;
        const bool local = slot >= firstLocal && slot < firstLocal + localCount;
        colors[slot] = new CColorSet(backdropX - ControlOutset, 10, slot);
        if (!local)
            colors[slot]->Disable();
        AddChild(colors[slot]);

        CDSImage::RasterRef background(resources->GetResource(GameResource::PlayerBackdrop, NULL));
        background->opacity = BackdropOpacity;
        AddChild(new CBitmap(backdropX, 53, background));
        CBulAnim* anim = new CBulAnim(avatarX, 68, slot);
        AddChild(anim);
        for (int i = 0; i < GameResource::TracksPerPlace; ++i) {
            CDSReference<IDSVideoSource> sequence(
                resources->GetResource(playerSequences[i], NULL), IDSVideoSource::interfaceInfo);
            anim->BindSequence(sequence);
        }
        CGame::BuildPlayerPalette(palette, owner->GetPlayerColor(slot));
        anim->SetTrack(DSRandom::Below(GameResource::TracksPerPlace), IDSAnim::PlayOnShow, palette);

        playerNames[slot] = new CEdit(
            ViewRect(backdropX - 12, 138, backdropX + 88, 150), MaxNameLength, 1, CDSFont::TextStyle::Center,
            GameResource::DefaultFont);
        if (!local)
            playerNames[slot]->Disable();
        AddChild(playerNames[slot]);
        if (local)
            AddChild(new CButton(
                Point(backdropX - ControlOutset, 170), gameTexts[GameText::Controls],
                localCommands[slot - firstLocal], false, CDSAudioBank::IconClickSample, NULL));
    }
    if (game->IsHost() && count > 1)
        AddChild(new CButton(Point(firstControlX, 208), gameTexts[GameText::GameType],
                             GameEvent::EditGameType, false, CDSAudioBank::IconClickSample, NULL));
    else
        AddChild(new CStaticText(
            Point(Margin, 210), gameTexts[GameText::GameTypeLabel], 2, GameResource::ButtonFont));
    AddChild(new CButton(Point(400, 210), gameTexts[GameText::Settings], GameEvent::Setup, false,
                         CDSAudioBank::IconClickSample, NULL));

    const int levelTop = 244;
    AddChild(
        new CStaticText(Point(Margin, levelTop), gameTexts[GameText::Levels], 2, GameResource::ButtonFont));

    levels = new CLevelList;
    int levelCount = game->LevelCount();
    for (int i = 0; i < levelCount; ++i)
        levels->AddLevel(game->GetLevel(i));
    AddChild(levels);
    if (!game->IsHost())
        levels->Disable();
    BuildLobbyChatPanel(this, game, 240, levelTop);

    const Point startPosition(MenuButtonX - PanelLeft, MenuButtonY - PanelTop);
    startButton = new CButton(
        startPosition, gameTexts[GameText::Start], CDSEventRecord::Accept, true, CButton::Silent, NULL);
    AddChild(startButton);
    startPrompt = NULL;
    if (!game->IsHost()) {
        startButton->Disable();
        startPrompt = new CStaticText(
            Point(startPosition.x, 495), gameTexts[GameText::StartPrompt], 2, GameResource::DefaultFont);
        AddChild(startPrompt);
        startPrompt->Hide();
        RegisterEventSlot(PromptTimer, PromptBlinkMs, EventSlot::PausedPeriodic);
    }
    AddChild(new CButton(Point(startPosition.x + ButtonSpacing, startPosition.y), gameTexts[GameText::Cancel],
                         CDSEventRecord::Cancel, false, CDSAudioBank::IconClickSample, NULL));
    reservedSerialFlag = false;
    duplicateSerialPending = false;
}

void* CStartGame2::CreateObject() {
    return new CStartGame2;
}

void CStartGame2::BuildLobbyChatPanel(CDSView* parent, CGame* game, int x, int y) {
    if (!game->HasNetwork())
        return;

    enum { ChatInset = 10, ChatItemWidth = 290, SelectorGap = 3, EditorTop = 174, SelectorInset = 4 };
    int editorRight = x + ChatWidth;
    CColorSwitch* selector = NULL;
    if (game->LocalPlayerCount() > 1) {
        selector = new CColorSwitch(0, 0, game);
        parent->AddChild(selector);
        const int width = selector->Width();
        selector->SetPosition(editorRight - width, y + EditorTop + SelectorInset);
        editorRight -= width + SelectorGap;
    }
    parent->AddChild(
        new CStaticText(CDSImage::Point(x, y), gameTexts[GameText::Chat], 2, GameResource::ButtonFont));
    RECT area;
    CChatList* list =
        new CChatList(CDSRect::Set(area, x + ChatInset, y + 26, x + ChatWidth, y + 166), ChatItemWidth, game);
    parent->AddChild(list);
    parent->AddChild(
        new CChatEdit(CDSRect::Set(area, x + ChatInset, y + EditorTop, editorRight, y + 206),
                      selector, list, game));
}
