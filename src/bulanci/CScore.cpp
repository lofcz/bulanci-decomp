#include "CScore.h"
#include "CDSClassRegistry.h"
#include "CGame.h"
#include "CStaticText.h"
#include "CLevelScore.h"
#include "CScoreItem.h"
#include "CDSApp.h"
#include "CBulanci.h"
#include "CDSFlxFile.h"
#include "CAnim.h"
#include "CDSAudioBank.h"
#include "CDSStaticTexts.h"
#include <Win32.h>
#include <stdlib.h>

enum {
    ScoreBackground = 0x100a4, HighScoreBoard = 0x10095, ScoreOverlay = 0x1012f,
    CenterText = CDSFont::TextStyle::Center | CDSFont::TextStyle::Middle,
    TracksPerPlace = 4, NoRecordPlace = GameSlot::PlayerCount - 1, ScoreRowHeight = 26
};

uint scoreStands[GameSlot::PlayerCount * GameSlot::PlayerCount] = {
    0x10096, 0, 0, 0,
    0x10097, 0x10098, 0, 0,
    0x10099, 0x1009a, 0x1009b, 0,
    0x1009c, 0x1009d, 0x1009e, 0x1009f
};
uint scoreSequences[GameSlot::PlayerCount * TracksPerPlace] = {
    0x100b4, 0x100b5, 0x100b6, 0x100b7,
    0x100b8, 0x100b9, 0x100ba, 0x100bb,
    0x100bc, 0x100bd, 0x100be, 0x100bf,
    0x100c0, 0x100c1, 0x100c2, 0x100c3
};
int scoreLeft[GameSlot::PlayerCount] = {136, 279, 423, 567};
int scoreTop[GameSlot::PlayerCount] = {240, 270, 300, 330};
int scoreColumns[CScoreItem::ColumnCount * 2] = {3, 49, 57, 150, 158, 217, 222, 281, 286, 345};
int scoreCaptions[CScoreItem::ColumnCount] = {
    GameText::Rank, GameText::Name, GameText::Kills, GameText::Deaths, GameText::Difference
};

// !FUNC 0x0047b860 BEGIN
ClassRegEntry scoreClass(CScore::ClassId, &windowClass, CScore::Create);
// !FUNC 0x0047b860 END

// !FUNC 0x0047e110 BEGIN
// !FUNC 0x0047e110 END

// !FUNC 0x0040abd0 BEGIN
int __cdecl CScore::ComparePlayers(const void* left, const void* right) {
    return static_cast<const RankedPlayer*>(right)->score - static_cast<const RankedPlayer*>(left)->score;
}
// !FUNC 0x0040abd0 END

// !FUNC 0x0040abe0 BEGIN
bool CScore::CDSView_OnKeyDown(uchar key, bool systemKey) {
    if (!systemKey && (key == VK_ESCAPE || key == VK_RETURN)) {
        EndModal(CDSEventRecord::Cancel);
        return true;
    }
    return CWindow::CDSView_OnKeyDown(key, systemKey);
}
// !FUNC 0x0040abe0 END

// !FUNC 0x0040bdd0 BEGIN
ClassRegEntry* CScore::GetObjectClassTable() {
    return &scoreClass;
}
// !FUNC 0x0040bdd0 END

// !FUNC 0x0040bde0 BEGIN
// !FUNC 0x0040bde0 END

// !FUNC 0x0040bdf0 BEGIN
// !FUNC 0x0040bdf0 END

// !FUNC 0x0040be00 BEGIN
// !FUNC 0x0040be00 END

// !FUNC 0x0040e120 BEGIN
CScore::~CScore() {
    scoreMusic->CDSAudioPlayer_Stop(true);
}
// !FUNC 0x0040e120 END

// !FUNC 0x0040efd0 BEGIN
void* __cdecl CScore::Create() {
    return new CScore;
}
// !FUNC 0x0040efd0 END

// !FUNC 0x0040f070 BEGIN
// !FUNC 0x0040f070 END

// !FUNC 0x00411010 BEGIN
CScore::CScore(CGame* game) : CWindow(ViewRect(0, 0, CBulanci::ScreenWidth, CBulanci::ScreenHeight), false) {
    RankedPlayer order[GameSlot::PlayerCount];
    uchar count = game->PlayerCount();
    while (count) {
        --count;
        order[count].slot = count;
        order[count].score = game->GetPlayerScoreForRanking(count);
    }
    count = game->PlayerCount();
    qsort(order, count, sizeof(order[0]), ComparePlayers);
    CScoreItem* newScore = NULL;
    if (game->PlayerCount() == 1)
        newScore = game->CGame_GetOrCreateLevelScore();

    IDSStorage* resources = dsApp->resources;
    CDSImage::RasterRef image;
    CDSView_AddChild(new CDSBitmap(0, 0, image.AssignResource(resources->GetResource(ScoreBackground, NULL))), NULL);
    int place = 0;
    int standWidth;
    count = game->PlayerCount();
    uint palette[CDSRasterBlit::MaxPaletteEntries];
    for (int color = 0; color < CDSRasterBlit::MaxPaletteEntries; ++color)
        palette[color] = 0xffffffff;
    for (uchar i = 0; i < count; ++i) {
        uchar slot = order[i].slot;
        CDSView_AddChild(new CDSBitmap(scoreLeft[i], 229, image.AssignResource(
            resources->GetResource(scoreStands[i * GameSlot::PlayerCount + place], NULL))), NULL);
        if (!i)
            standWidth = image->dimensions.x;
        CDSAnim* animation = new CDSAnim(scoreLeft[i] + 33, scoreTop[place], NULL, 0);
        CDSView_AddChild(animation, NULL);
        if (game->PlayerCount() == 1 && !newScore)
            place = NoRecordPlace;
        for (int track = 0; track < TracksPerPlace; ++track) {
            CDSStreamReference<IDSVideoSource> sequence(
                resources->GetResource(scoreSequences[place * TracksPerPlace + track], NULL), videoSourceInterface);
            animation->BindSequence(sequence);
        }
        if (game->PlayerCount() == 1)
            place = 0;
        CGame::BuildTeamPaletteLut(palette, game->GetPlayerColor(slot));
        animation->SetTrack(rand() * TracksPerPlace / (RAND_MAX + 1), IDSAnim::PlayOnShow, palette);
        int y = scoreTop[place] - 28;
        if (i + 1 < count && order[i + 1].score < order[i].score)
            ++place;

        CStaticText* name = new CStaticText(ViewRect(scoreLeft[i], y, scoreLeft[i] + standWidth, y + 18),
            game->GetPlayerName(slot), 1, CenterText, CStaticText::DefaultFont);
        name->customColor = true;
        CDSView_AddChild(name, NULL);
        CDsString label;
        const int deathCount = game->players[slot].deathCount;
        const wchar_t* deathText = gameTexts[GameText::DeathsFormat];
        label.Format(deathText, deathCount);
        CStaticText* deaths = new CStaticText(ViewRect(scoreLeft[i], 485, scoreLeft[i] + standWidth, 500),
            label, 1, CenterText, CStaticText::DefaultFont);
        deaths->customColor = true;
        CDSView_AddChild(deaths, NULL);
        const uint score = game->players[slot].score;
        const wchar_t* scoreText = gameTexts[GameText::KillsFormat];
        label.Format(scoreText, score);
        CStaticText* kills = new CStaticText(ViewRect(scoreLeft[i], 471, scoreLeft[i] + standWidth, 486),
            label, 1, CenterText, CStaticText::DefaultFont);
        kills->customColor = true;
        CDSView_AddChild(kills, NULL);
        uint colors[2] = {0, 0};
        y = 452;
        for (uchar other = 0; other < GameSlot::PlayerCount; ++other) {
            if (static_cast<int>(game->players[slot].scoreBySlot[other]) > 0) {
                colors[1] = CGame::CopyDefaultPaletteSeed(game->GetPlayerColor(other)).value;
                if (colors[1] == 0x5f5f5f)
                    colors[1] = 0x2f2f2f;
                CDsString amount;
                amount.Assign(static_cast<long>(game->players[slot].scoreBySlot[other]));
                CStaticText* marker = new CStaticText(ViewRect(scoreLeft[i] - 15, y, scoreLeft[i] + standWidth - 15, y + 18),
                    L"\x1f", 1, CenterText, CStaticText::DefaultFont);
                marker->CStaticText_SetStyle(colors, 2);
                marker->customColor = true;
                CDSView_AddChild(marker, NULL);
                CStaticText* number = new CStaticText(ViewRect(scoreLeft[i] + 5, y, scoreLeft[i] + standWidth + 5, y + 18),
                    amount, 1, CenterText, CStaticText::DefaultFont);
                number->customColor = true;
                CDSView_AddChild(number, NULL);
                y -= 14;
            }
        }
    }
    if (game->PlayerCount() == 1) {
        CDSImage::RasterRef board(resources->GetResource(HighScoreBoard, NULL));
        board->opacity = 128;
        CDSView_AddChild(new CDSBitmap(CScoreItem::BoardLeft, 190, board), NULL);
        ViewRect rect;
        rect.topLeft.y = 191;
        rect.bottomRight.y = 214;
        for (int col = 0; col < CScoreItem::ColumnCount; ++col) {
            rect.topLeft.x = scoreColumns[col * 2] + CScoreItem::BoardLeft;
            rect.bottomRight.x = scoreColumns[col * 2 + 1] + CScoreItem::BoardLeft;
            CStaticText* text = new CStaticText(rect, gameTexts[scoreCaptions[col]], 1, CenterText, CStaticText::DefaultFont);
            text->customColor = true;
            CDSView_AddChild(text, NULL);
        }
        CDSChain& scores = game->FindLevelScore()->scores;
        CScoreItem* item = static_cast<CScoreItem*>(scores.GetFirst());
        bool highlight = false;
        int rank = 1;
        int highlighted = 0;
        while (item) {
            rect.topLeft.y += ScoreRowHeight;
            rect.bottomRight.y += ScoreRowHeight;
            if (newScore) {
                highlight = newScore->Matches(*item) && !highlighted;
                if (highlight)
                    highlighted = true;
            }
            item->RenderHighScoreRow(this, scoreColumns, rect, rank, highlight);
            CScoreItem* previous = item;
            item = static_cast<CScoreItem*>(scores.GetNext(item));
            if (!item || !previous->TiedWith(*item))
                ++rank;
        }
    }
    CDSStreamReference<IDSVideoSource> overlay(
        resources->GetResource(ScoreOverlay, NULL), videoSourceInterface);
    CDSView_AddChild(new CAnim(120, 50, overlay, IDSAnim::PlayOnShow), NULL);
    scoreMusic.Reset(CDSAudioBank::TriggerBankSample(CDSAudioPlayer::MusicChannel, NULL,
        CDSAudioBank::ScoreSample, 0, NULL, true));
    scoreMusic->CDSAudioPlayer_Play(false);
}
// !FUNC 0x00411010 END
