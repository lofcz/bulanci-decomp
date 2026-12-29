#include "CStartGame2.h"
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

#include "CBulAnim.h"
#include "SequenceRef.h"
#include "CBitmap.h"
#include "Runtime.h"

static const uint playerSequences[] = { 0x100b4, 0x100b5, 0x100b6, 0x100b7 };
static ushort localCommands[] = { 210, 211, 212 };

// !FUNC 0x0047b680 BEGIN
ClassRegEntry startGame2Class(0x7e7, reinterpret_cast<ClassRegEntry*>(&DAT_004b335c), CStartGame2::CreateObject);
// !FUNC 0x0047b680 END

// !FUNC 0x0047e070 BEGIN
// Compiler-generated cleanup for startGame2Class.
// !FUNC 0x0047e070 END

// !FUNC 0x0047b6b0 BEGIN
CDSInterfaceLink startGame2Updated(&startGame2Class, &DAT_004b7c40,
    CastClassInterface<CStartGame2, IDSUpdated>);
// !FUNC 0x0047b6b0 END

// !FUNC 0x0047e080 BEGIN
// Compiler-generated cleanup for startGame2Updated.
// !FUNC 0x0047e080 END

// !FUNC 0x0040baa0 BEGIN
/* 40BAA0-40BB31 00091 */
CStartGame2::CStartGame2() {}
// !FUNC 0x0040baa0 END

// !FUNC 0x0040bb40 BEGIN
/* 40BB40-40BB46 00006 */
char** CStartGame2::GetObjectClassTable() {
    return reinterpret_cast<char**>(&startGame2Class);
}
// !FUNC 0x0040bb40 END

// !FUNC 0x0040bb50 BEGIN
/* 40BB50-40BB58 00008 */
// Compiler-generated deleting destructor thunk at this + 0x70.
// !FUNC 0x0040bb50 END

// !FUNC 0x0040bb60 BEGIN
/* 40BB60-40BB68 00008 */
// Compiler-generated deleting destructor thunk at this + 0x18.
// !FUNC 0x0040bb60 END

// !FUNC 0x0040bb70 BEGIN
/* 40BB70-40BB78 00008 */
// Compiler-generated deleting destructor thunk at this + 0x4.
// !FUNC 0x0040bb70 END

// !FUNC 0x0040bb80 BEGIN
/* 40BB80-40BB88 00008 */
// Compiler-generated deleting destructor thunk at this + 0x10.
// !FUNC 0x0040bb80 END

// !FUNC 0x0040bb90 BEGIN
/* 40BB90-40BBEA 0005A */
// Implicit virtual destructor.
// !FUNC 0x0040bb90 END

// !FUNC 0x0040d520 BEGIN
/* 40D520-40D570 00050 */
void CStartGame2::OnTimer(uint) {
    if (!duplicateWarning)
        return;
    if (warningPending) {
        duplicateWarning->SetLabel(L"Cannot start the game - duplicated serial numbers !");
        warningPending = false;
    }
    if (duplicateWarning->IsVisible())
        duplicateWarning->Hide();
    else
        duplicateWarning->Show();
}
// !FUNC 0x0040d520 END

// !FUNC 0x0040d570 BEGIN
/* 40D570-40D6A3 00133 */
void CStartGame2::UpdateGamemodeCaption() {
    uint limit;
    uchar mode = game->GetModeAndScoreLimit(limit);
    CDsString text;
    const uint* messages = reinterpret_cast<const uint*>(&DAT_004ae6fc);
    const wchar_t* format = PTR_PTR_004afbbc[messages[mode]];
    text.Format(format, limit);
    if (!caption) {
        caption = new CStaticText(CDSImage::Point(121, 212), text, 2, 0x100af);
        CDSView_AddChild(caption, 0);
    } else {
        caption->SetLabel(text);
    }
}
// !FUNC 0x0040d570 END

// !FUNC 0x0040d6b0 BEGIN
/* 40D6B0-40D7E0 00130 */
void CStartGame2::OnEvent(ushort message, uint first, uint second) {
    switch (message) {
    case 0xde:
        colors[first]->SetColorIndex(game->GetPlayerColor(uchar(first)));
        return;
    case 0xdd:
        playerNames[first]->SetText(game->GetPlayerName(uchar(first)), true);
        return;
    case 0xe0:
        UpdateGamemodeCaption();
        return;
    case 0xdf:
        levels->SelectLevel(game->level);
        return;
    case 0xe3:
        if (first == 1) {
            startButton->CDSView_EnableWidget();
            Scheduler_ResumeSlot(0, -1);
        }
        break;
    case 0xe1:
        SendEvent(0x400, 0xe1, first, second);
        break;
    }
    CDSView::OnEvent(message, first, second);
}
// !FUNC 0x0040d6b0 END

// !FUNC 0x0040d7e0 BEGIN
/* 40D7E0-40D928 00148 */
void CStartGame2::CDSApp_BroadcastSyntheticEventToChildren(ushort message, uint first, uint second) {
    switch (message) {
    case 0xd0:
        if (first == reinterpret_cast<uint>(levels) && levels->SelectionCount() == 1) {
            CBulanciConfigStore::Level* level = levels->SelectedLevel();
            game->SetSelectedLevel(level->name, this);
        }
        break;
    case 0xd1:
        game->SetPlayerColor(uchar(first), uchar(first >> 8), this);
        break;
    case 0xd6: {
        uchar count = game->PlayerCount();
        for (uchar i = 0; i < count; ++i) {
            if (playerNames[i] == reinterpret_cast<CEdit*>(first)) {
                game->SetPlayerName(i, reinterpret_cast<CEdit*>(first)->Text(), this);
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
// VC8-generated IDSUpdated GetOwner adjustor.
// !FUNC 0x0040e760 END

// !FUNC 0x0040e770 BEGIN
// VC8-generated IDSUpdated ReleaseObject adjustor.
// !FUNC 0x0040e770 END

// !FUNC 0x0040ed90 BEGIN
/* 40ED90-40EDAE 0001E */
// Compiler-generated scalar deleting destructor.
// !FUNC 0x0040ed90 END

// !FUNC 0x0040f610 BEGIN
/* 40F610-40F7C6 001B6 */
bool CStartGame2::CanLoseFocus(int reason) {
    if (ushort(reason) == 0x8002) {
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
                    const wchar_t* format = PTR_PTR_004afbbc[55];
                    message.Format(format, name.Data());
                    if (CMsgDialog::ShowModal(message) == 0x8004)
                        PostEvent(0x100, 0x8004, 0, 0);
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
/* 40FC20-40FDF7 001D7 */
void CStartGame2::CDSApp_RouteSyntheticCloseEvent(ushort message, uint first, uint second) {
    uchar index;
    switch (message) {
    case 210: index = 0; break;
    case 211: index = 1; break;
    case 212: index = 2; break;
    case 218: {
        CGameTypeDlg settings(game);
        CGame::RoundSettings values = game->round;
        settings.CDSView::LoadViewData(&values);
        switch (settings.CDSView_DoModal(this)) {
        case 0x8004:
            EndModal(0x8004);
            break;
        case 0x8002:
            settings.CDSView::SaveViewData(&values);
            game->SetGameType(values.gameType, values.scoreLimits[values.gameType], 0);
            if (game->IsCommitted())
                game->SetGameOption(values.field19D, 0);
            break;
        }
        return;
    }
    case 236:
        static_cast<CBulanci*>(DAT_004b3b88)->ShowSetupDialog(this);
        return;
    default:
        CDSView::CDSApp_RouteSyntheticCloseEvent(message, first, second);
        return;
    }

    CKeybShow keyboard(game->CGame_GetControlBindingTable(game->FirstLocalPlayer() + index));
    if (keyboard.CDSView_DoModal(this) == 0x8004)
        EndModal(0x8004);
}
// !FUNC 0x0040fc20 END

// !FUNC 0x004104f0 BEGIN
/* 4104F0-410E1C 0092C */
// Unmatched. The caller at 4147CF passes its CGame pointer to the lobby.
CStartGame2::CStartGame2(CGame* owner)
    : CWindow(ViewRect(230, 50, 760, 560), false), game(owner), caption(0) {
    uchar count = owner->PlayerCount();
    uchar firstLocal = owner->FirstLocalPlayer();
    uchar localCount = owner->LocalPlayerCount();
    EnableOptions(0x40);
    IDSStorage* resources = static_cast<CDSApp*>(DAT_004b3b88)->resources;
    uint palette[256];
    for (int i = 0; i < 256; ++i)
        palette[i] = 0xffffffff;

    typedef CDSImage::Point Point;
    for (uchar slot = 0; slot < count; ++slot) {
        int x = 34 + slot * 130;
        bool local = slot >= firstLocal && slot < firstLocal + localCount;
        colors[slot] = new CColorSet(x - 3, 10, slot);
        if (!local)
            colors[slot]->CDSView_DisableWidget();
        AddChild(colors[slot]);

        CDSImage::RasterRef background(resources->GetResource(0x1001b, 0));
        background->opacity = 128;
        AddChild(new CBitmap(x, 53, background.image));
        CBulAnim* anim = new CBulAnim(x + 10, 68, slot);
        AddChild(anim);
        for (int i = 0; i < 4; ++i) {
            SequenceRef sequence(resources->GetResource(playerSequences[i], 0));
            anim->BindSequence(sequence.source);
        }
        CGame::BuildTeamPaletteLut(palette, owner->GetPlayerColor(slot));
        anim->SetTrack(Runtime::MSVCRT::_rand() * 4 / 32768, 1, palette);

        playerNames[slot] = new CEdit(ViewRect(x - 12, 138, x + 88, 150), 40, 1, 1, 0x100af);
        if (!local)
            playerNames[slot]->CDSView_DisableWidget();
        AddChild(playerNames[slot]);
        if (local)
            AddChild(new CButton(Point(x - 3, 170), PTR_PTR_004afbbc[49],
                                  localCommands[slot - firstLocal], false, 20, 0));
    }
    if (!game->config.firstLocalPlayer && count > 1)
        AddChild(new CButton(Point(31, 208), PTR_PTR_004afbbc[51], 0xda, false, 20, 0));
    else
        AddChild(new CStaticText(Point(20, 210), PTR_PTR_004afbbc[50], 2, 0x100ae));
    AddChild(new CButton(Point(400, 210), PTR_PTR_004afbbc[87], 0xec, false, 20, 0));
    AddChild(new CStaticText(Point(20, 244), PTR_PTR_004afbbc[52], 2, 0x100ae));

    levels = new CLevelList;
    int levelCount = game->levelNames.count;
    for (int i = 0; i < levelCount; ++i)
        levels->AddLevel(game->GetLevel(i));
    AddChild(levels);
    if (game->config.firstLocalPlayer)
        levels->CDSView_DisableWidget();
    BuildLobbyChatPanel(this, game, 240, 244);

    startButton = new CButton(Point(40, 466), PTR_PTR_004afbbc[54], 0x8002, true, -1, 0);
    AddChild(startButton);
    duplicateWarning = 0;
    if (game->config.firstLocalPlayer) {
        startButton->CDSView_DisableWidget();
        duplicateWarning = new CStaticText(Point(40, 495), PTR_PTR_004afbbc[106], 2, 0x100af);
        AddChild(duplicateWarning);
        duplicateWarning->Hide();
        Scheduler_RegisterEventSlot(0, 500, 7);
    }
    AddChild(new CButton(Point(140, 466), PTR_PTR_004afbbc[30], 0x8003, false, 20, 0));
    fieldBD = false;
    warningPending = false;
}
// !FUNC 0x004104f0 END

// !FUNC 0x0040ed20 BEGIN
/* 40ED20-40ED87 00067 */
void* CStartGame2::CreateObject() {
    return new CStartGame2;
}
// !FUNC 0x0040ed20 END

static inline const RECT& ChatRect(RECT& area, int left, int top, int right, int bottom) {
    area.left = left;
    area.top = top;
    area.right = right;
    area.bottom = bottom;
    return area;
}

// !FUNC 0x004102d0 BEGIN
/* 4102D0-4104E3 00213 */
void CStartGame2::BuildLobbyChatPanel(CDSView* parent, CGame* game, int x, int y) {
    if (!game->HasNetwork())
        return;

    int right = x + 270;
    CColorSwitch* selector = 0;
    if (game->LocalPlayerCount() > 1) {
        selector = new CColorSwitch(0, 0, game);
        parent->CDSView_AddChild(selector, 0);
        const CDSRect& bounds = selector->GetBounds();
        int width = bounds.right - bounds.left;
        selector->SetPosition(right - width, y + 178);
        right = right - width - 3;
    }
    parent->CDSView_AddChild(new CStaticText(CDSImage::Point(x, y), PTR_PTR_004afbbc[53], 2, 0x100ae), 0);
    RECT area;
    CChatList* list = new CChatList(ChatRect(area, x + 10, y + 26, x + 270, y + 166), 290, game);
    parent->CDSView_AddChild(list, 0);
    parent->CDSView_AddChild(new CChatEdit(ChatRect(area, x + 10, y + 174, right, y + 206), selector, list, game), 0);
}
// !FUNC 0x004102d0 END
