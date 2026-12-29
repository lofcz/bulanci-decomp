#include "CScore.h"
#include "CDSClassRegistry.h"
#include "CGame.h"
#include "CStaticText.h"
#include "CLevelScore.h"
#include "CScoreItem.h"
#include "CDSApp.h"
#include "SequenceRef.h"
#include "CAnim.h"
#include "CDSAudioBank.h"
#include "Runtime.h"

uint scoreStands[16] = {
    0x10096, 0, 0, 0,
    0x10097, 0x10098, 0, 0,
    0x10099, 0x1009a, 0x1009b, 0,
    0x1009c, 0x1009d, 0x1009e, 0x1009f
};
uint scoreSequences[16] = {
    0x100b4, 0x100b5, 0x100b6, 0x100b7,
    0x100b8, 0x100b9, 0x100ba, 0x100bb,
    0x100bc, 0x100bd, 0x100be, 0x100bf,
    0x100c0, 0x100c1, 0x100c2, 0x100c3
};
int scoreLeft[4] = {136, 279, 423, 567};
int scoreTop[4] = {240, 270, 300, 330};
int scoreColumns[10] = {3, 49, 57, 150, 158, 217, 222, 281, 286, 345};
int scoreCaptions[5] = {100, 102, 103, 104, 105};

// !FUNC 0x0047b860 BEGIN
ClassRegEntry scoreClass(0x7ff, reinterpret_cast<ClassRegEntry*>(&DAT_004b335c), CScore::Create);
// !FUNC 0x0047b860 END

// !FUNC 0x0047e110 BEGIN
// Compiler-generated exit callback for scoreClass.
// !FUNC 0x0047e110 END

// !FUNC 0x0040abd0 BEGIN
/* 40ABD0-40ABDF 0000F */
int __cdecl CScore::ComparePlayers(const void* left, const void* right) {
    return static_cast<const RankedPlayer*>(right)->score - static_cast<const RankedPlayer*>(left)->score;
}
// !FUNC 0x0040abd0 END

// !FUNC 0x0040abe0 BEGIN
/* 40ABE0-40AC12 00032 */
bool CScore::CDSView_OnKeyDown(uchar key, bool repeat) {
    if (!repeat && (key == 27 || key == 13)) {
        EndModal(0x8003);
        return true;
    }
    return CWindow::CDSView_OnKeyDown(key, repeat);
}
// !FUNC 0x0040abe0 END

// !FUNC 0x0040bdd0 BEGIN
/* 40BDD0-40BDD6 00006 */
ClassRegEntry* CScore::GetObjectClassTable() {
    return &scoreClass;
}
// !FUNC 0x0040bdd0 END

// !FUNC 0x0040bde0 BEGIN
// Generated from the virtual destructor.
// !FUNC 0x0040bde0 END

// !FUNC 0x0040bdf0 BEGIN
// Generated from the virtual destructor.
// !FUNC 0x0040bdf0 END

// !FUNC 0x0040be00 BEGIN
// Generated from the virtual destructor.
// !FUNC 0x0040be00 END

// !FUNC 0x0040e120 BEGIN
/* 40E120-40E1A8 00088 */
CScore::~CScore() {
    audio.player->CDSAudioPlayer_Stop(1);
}
// !FUNC 0x0040e120 END

// !FUNC 0x0040efd0 BEGIN
/* 40EFD0-40F064 00094 */
void* __cdecl CScore::Create() {
    return new CScore;
}
// !FUNC 0x0040efd0 END

// !FUNC 0x0040f070 BEGIN
// Generated from the virtual destructor.
// !FUNC 0x0040f070 END

// !FUNC 0x00411010 BEGIN
/* 411010-411B4B 00B3B */
CScore::CScore(CGame* game) : CWindow(ViewRect(0, 0, 800, 600), false) {
    RankedPlayer order[4];
    uchar count = game->PlayerCount();
    while (count) {
        --count;
        order[count].slot = count;
        order[count].score = game->GetPlayerScoreForRanking(count);
    }
    count = game->PlayerCount();
    qsort(order, count, sizeof(RankedPlayer), ComparePlayers);
    CScoreItem* current = 0;
    if (game->PlayerCount() == 1)
        current = game->CGame_GetOrCreateLevelScore();

    IDSStorage* resources = static_cast<CDSApp*>(DAT_004b3b88)->resources;
    CDSImage::RasterRef image;
    CDSView_AddChild(new CDSBitmap(0, 0, image.AssignResource(resources->GetResource(0x100a4, 0))), 0);
    int place = 0;
    int width;
    count = game->PlayerCount();
    uint palette[256];
    for (int color = 0; color < 256; ++color)
        palette[color] = 0xffffffff;
    for (uchar i = 0; i < count; ++i) {
        uchar slot = order[i].slot;
        CDSView_AddChild(new CDSBitmap(scoreLeft[i], 229, image.AssignResource(resources->GetResource(scoreStands[i * 4 + place], 0))), 0);
        if (!i)
            width = image->dimensions.x;
        CDSAnim* animation = new CDSAnim(scoreLeft[i] + 33, scoreTop[place], 0, 0);
        CDSView_AddChild(animation, 0);
        if (game->PlayerCount() == 1 && !current)
            place = 3;
        for (int track = 0; track < 4; ++track) {
            SequenceRef sequence(resources->GetResource(scoreSequences[place * 4 + track], 0));
            animation->BindSequence(sequence.source);
        }
        if (game->PlayerCount() == 1)
            place = 0;
        CGame::BuildTeamPaletteLut(palette, game->GetPlayerColor(slot));
        animation->SetTrack(Runtime::MSVCRT::_rand() * 4 / 32768, 1, palette);
        int y = scoreTop[place] - 28;
        if (i + 1 < count && order[i + 1].score < order[i].score)
            ++place;

        CStaticText* name = new CStaticText(ViewRect(scoreLeft[i], y, scoreLeft[i] + width, y + 18), game->GetPlayerName(slot), 1, 5, 0x100af);
        name->customColor = true;
        CDSView_AddChild(name, 0);
        CDsString label;
        const int deathCount = game->players[slot].deathCount;
        const wchar_t* deathText = PTR_PTR_004afbbc[97];
        label.Format(deathText, deathCount);
        CStaticText* deaths = new CStaticText(ViewRect(scoreLeft[i], 485, scoreLeft[i] + width, 500), label, 1, 5, 0x100af);
        deaths->customColor = true;
        CDSView_AddChild(deaths, 0);
        const uint score = game->players[slot].score;
        const wchar_t* scoreText = PTR_PTR_004afbbc[91];
        label.Format(scoreText, score);
        CStaticText* kills = new CStaticText(ViewRect(scoreLeft[i], 471, scoreLeft[i] + width, 486), label, 1, 5, 0x100af);
        kills->customColor = true;
        CDSView_AddChild(kills, 0);
        uint colors[2] = {0, 0};
        y = 452;
        for (uchar other = 0; other < 4; ++other) {
            if (static_cast<int>(game->players[slot].scoreBySlot[other]) > 0) {
                colors[1] = CGame::CopyDefaultPaletteSeed(game->GetPlayerColor(other)).value;
                if (colors[1] == 0x5f5f5f)
                    colors[1] = 0x2f2f2f;
                CDsString amount;
                amount.Assign(static_cast<long>(game->players[slot].scoreBySlot[other]));
                CStaticText* marker = new CStaticText(ViewRect(scoreLeft[i] - 15, y, scoreLeft[i] + width - 15, y + 18),
                    L"\x1f", 1, 5, 0x100af);
                marker->CStaticText_SetStyle(colors, 2);
                marker->customColor = true;
                CDSView_AddChild(marker, 0);
                CStaticText* number = new CStaticText(ViewRect(scoreLeft[i] + 5, y, scoreLeft[i] + width + 5, y + 18),
                    amount, 1, 5, 0x100af);
                number->customColor = true;
                CDSView_AddChild(number, 0);
                y -= 14;
            }
        }
    }
    if (game->PlayerCount() == 1) {
        CDSImage::RasterRef board(resources->GetResource(0x10095, 0));
        board->opacity = 128;
        CDSView_AddChild(new CDSBitmap(330, 190, board), 0);
        ViewRect rect;
        rect.topLeft.y = 191;
        rect.bottomRight.y = 214;
        for (int col = 0; col < 5; ++col) {
            rect.topLeft.x = scoreColumns[col * 2] + 330;
            rect.bottomRight.x = scoreColumns[col * 2 + 1] + 330;
            CStaticText* text = new CStaticText(rect, PTR_PTR_004afbbc[scoreCaptions[col]], 1, 5, 0x100af);
            text->customColor = true;
            CDSView_AddChild(text, 0);
        }
        CDSChain& scores = game->FindLevelScore()->scores;
        CScoreItem* item = static_cast<CScoreItem*>(scores.GetFirst());
        bool highlight = false;
        int rank = 1;
        bool found = false;
        while (item) {
            rect.topLeft.y += 26;
            rect.bottomRight.y += 26;
            if (current) {
                highlight = current->Matches(*item) && !found;
                if (highlight)
                    found = true;
            }
            item->RenderHighScoreRow(this, scoreColumns, rect, rank, highlight);
            CScoreItem* previous = item;
            item = static_cast<CScoreItem*>(scores.GetNext(item));
            if (!item || previous->deaths - previous->kills != item->deaths - item->kills)
                ++rank;
        }
    }
    SequenceRef overlay(resources->GetResource(0x1012f, 0));
    CDSView_AddChild(new CAnim(120, 50, overlay.source, 1), 0);
    CDSAudioPlayer* sound = CDSAudioBank::TriggerBankSample(2, 0, 29, 0, 0, true);
    if (audio.player)
        audio.player->ReleaseObject();
    audio.player = sound;
    sound->CDSAudioPlayer_Play(0);
}
// !FUNC 0x00411010 END

