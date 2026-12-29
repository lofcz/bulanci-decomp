#include "CScore.h"
#include "GameResource.h"
#include "GameSample.h"
#include "CDSClassRegistry.h"
#include "CGame.h"
#include "CStaticText.h"
#include "CLevelScore.h"
#include "CScoreItem.h"
#include "CDSApp.h"
#include "CBulanci.h"
#include "IDSVideoSource.h"
#include "CAnim.h"
#include "CDSAnim.h"
#include "CDSBitmap.h"
#include "CDSAudioBank.h"
#include "CDSStaticTexts.h"
#include <Win32.h>
#include "DSRandom.h"
#include <stdlib.h>

enum {
    CenterText = CDSFont::TextStyle::Center | CDSFont::TextStyle::Middle,
    NoRecordPlace = GameSlot::PlayerCount - 1, ScoreRowHeight = 26,
    StandTop = 229, ActorOffset = 33, NameOffset = 28, LabelHeight = 18,
    StatRowStep = 14, TotalLabelHeight = 15, KillsTop = 471, DeathsTop = KillsTop + StatRowStep,
    MarkerOffset = -15, CountOffset = 5, VampireMarkerTint = 0x2f2f2f,
    BoardTop = 190, HeaderHeight = 23, BoardOpacity = 128
};

static uint scoreStands[GameSlot::PlayerCount][GameSlot::PlayerCount] = {
    {GameResource::Stand1First, 0, 0, 0},
    {GameResource::Stand2First, GameResource::Stand2Second, 0, 0},
    {GameResource::Stand3First, GameResource::Stand3Second, GameResource::Stand3Third, 0},
    {GameResource::Stand4First, GameResource::Stand4Second, GameResource::Stand4Third, GameResource::Stand4Fourth}
};
static uint scoreSequences[GameSlot::PlayerCount][GameResource::TracksPerPlace] = {
    {GameResource::FirstPlaceA, GameResource::FirstPlaceB, GameResource::FirstPlaceC, GameResource::FirstPlaceD},
    {GameResource::SecondPlaceA, GameResource::SecondPlaceB, GameResource::SecondPlaceC, GameResource::SecondPlaceD},
    {GameResource::ThirdPlaceA, GameResource::ThirdPlaceB, GameResource::ThirdPlaceC, GameResource::ThirdPlaceD},
    {GameResource::FourthPlaceA, GameResource::FourthPlaceB, GameResource::FourthPlaceC, GameResource::FourthPlaceD}
};
static int scoreLeft[GameSlot::PlayerCount] = { 136, 279, 423, 567 };
static int scoreTop[GameSlot::PlayerCount] = { 240, 270, 300, 330 };
static CScoreItem::ColumnBounds scoreColumns[CScoreItem::ColumnCount] = {
    {3, 49}, {57, 150}, {158, 217}, {222, 281}, {286, 345}
};
static int scoreCaptions[CScoreItem::ColumnCount] = {
    GameText::Rank, GameText::Name, GameText::Kills, GameText::Deaths, GameText::Difference
};

static inline ViewRect StandLabelBounds(int column, int width, int y, int height = LabelHeight) {
    return ViewRect(scoreLeft[column], y, scoreLeft[column] + width, y + height);
}

ClassRegEntry CScore::classInfo(ClassId, &CWindow::classInfo, CreateObject);

int __cdecl CScore::ComparePlayers(const void* left, const void* right) {
    return static_cast<const RankedPlayer*>(right)->score - static_cast<const RankedPlayer*>(left)->score;
}

bool CScore::OnKeyDown(uchar key, bool systemKey) {
    if (!systemKey && (key == VK_ESCAPE || key == VK_RETURN)) {
        EndModal(CDSEventRecord::Cancel);
        return true;
    }
    return CWindow::OnKeyDown(key, systemKey);
}

ClassRegEntry* CScore::GetObjectClassTable() {
    return &classInfo;
}

CScore::~CScore() {
    scoreMusic->Stop(true);
}

void* __cdecl CScore::CreateObject() {
    return new CScore;
}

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
        newScore = game->RecordLevelScore();

    IDSStorage* resources = dsApp->resources;
    CDSImage::RasterRef image;
    AddChild(new CDSBitmap(
        0, 0, image.AssignResource(resources->GetResource(GameResource::ScoreBackground, NULL))));
    int place = 0;
    int standWidth;
    count = game->PlayerCount();
    uint palette[CDSRasterBlit::MaxPaletteEntries];
    CGame::ClearTeamPalette(palette);
    for (uchar i = 0; i < count; ++i) {
        uchar slot = order[i].slot;
        AddChild(new CDSBitmap(scoreLeft[i], StandTop,
                               image.AssignResource(resources->GetResource(scoreStands[i][place], NULL))));
        if (!i)
            standWidth = image->dimensions.x;
        CDSAnim* animation = new CDSAnim(scoreLeft[i] + ActorOffset, scoreTop[place], NULL, 0);
        AddChild(animation);
        if (game->PlayerCount() == 1 && !newScore)
            place = NoRecordPlace;
        for (int track = 0; track < GameResource::TracksPerPlace; ++track) {
            CDSReference<IDSVideoSource> sequence(
                resources->GetResource(scoreSequences[place][track], NULL), IDSVideoSource::interfaceInfo);
            animation->BindSequence(sequence);
        }
        if (game->PlayerCount() == 1)
            place = 0;
        CGame::BuildPlayerPalette(palette, game->GetPlayerColor(slot));
        animation->SetTrack(DSRandom::Below(GameResource::TracksPerPlace), IDSAnim::PlayOnShow, palette);
        int y = scoreTop[place] - NameOffset;
        if (i + 1 < count && order[i + 1].score < order[i].score)
            ++place;

        CStaticText* name = new CStaticText(
            StandLabelBounds(i, standWidth, y), game->GetPlayerName(slot), 1, CenterText,
            GameResource::DefaultFont);
        name->UseGlyphColors();
        AddChild(name);
        CDsString label;
        const int deathCount = game->GetPlayerDeathCount(slot);
        const wchar_t* deathText = gameTexts[GameText::DeathsFormat];
        label.Format(deathText, deathCount);
        CStaticText* deaths = new CStaticText(
            StandLabelBounds(i, standWidth, DeathsTop, TotalLabelHeight), label, 1, CenterText,
            GameResource::DefaultFont);
        deaths->UseGlyphColors();
        AddChild(deaths);
        const uint score = game->GetPlayerKills(slot);
        const wchar_t* scoreText = gameTexts[GameText::KillsFormat];
        label.Format(scoreText, score);
        CStaticText* kills = new CStaticText(
            StandLabelBounds(i, standWidth, KillsTop, TotalLabelHeight), label, 1, CenterText,
            GameResource::DefaultFont);
        kills->UseGlyphColors();
        AddChild(kills);
        uint colors[2] = { 0, 0 };
        y = 452;
        for (uchar other = 0; other < GameSlot::PlayerCount; ++other) {
            if (static_cast<int>(game->GetPlayerKills(slot, other)) > 0) {
                colors[1] = CGame::GetPlayerTint(game->GetPlayerColor(other)).value;
                if (colors[1] == CGame::VampireTint)
                    colors[1] = VampireMarkerTint;
                CDsString amount;
                amount.Assign(static_cast<long>(game->GetPlayerKills(slot, other)));
                CStaticText* marker = new CStaticText(
                    ViewRect(scoreLeft[i] + MarkerOffset, y, scoreLeft[i] + standWidth + MarkerOffset,
                             y + LabelHeight),
                    L"\x1f", 1, CenterText, GameResource::DefaultFont);
                marker->SetColors(colors, _countof(colors));
                marker->UseGlyphColors();
                AddChild(marker);
                CStaticText* number = new CStaticText(
                    ViewRect(scoreLeft[i] + CountOffset, y, scoreLeft[i] + standWidth + CountOffset,
                             y + LabelHeight),
                    amount, 1, CenterText, GameResource::DefaultFont);
                number->UseGlyphColors();
                AddChild(number);
                y -= StatRowStep;
            }
        }
    }
    if (game->PlayerCount() == 1) {
        CDSImage::RasterRef board(resources->GetResource(GameResource::HighScoreBoard, NULL));
        board->opacity = BoardOpacity;
        AddChild(new CDSBitmap(CScoreItem::BoardLeft, BoardTop, board));
        ViewRect rect;
        rect.topLeft.y = BoardTop + 1;
        rect.bottomRight.y = rect.topLeft.y + HeaderHeight;
        for (int col = 0; col < CScoreItem::ColumnCount; ++col) {
            rect.topLeft.x = scoreColumns[col].left + CScoreItem::BoardLeft;
            rect.bottomRight.x = scoreColumns[col].right + CScoreItem::BoardLeft;
            CStaticText* text = new CStaticText(
                rect, gameTexts[scoreCaptions[col]], 1, CenterText, GameResource::DefaultFont);
            text->UseGlyphColors();
            AddChild(text);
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
    CDSReference<IDSVideoSource> overlay(
        resources->GetResource(GameResource::ScoreOverlay, NULL), IDSVideoSource::interfaceInfo);
    AddChild(new CAnim(120, 50, overlay, IDSAnim::PlayOnShow));
    scoreMusic.Reset(
        CDSAudioBank::TriggerBankSample(CDSAudioPlayer::MusicChannel, NULL, GameSample::Score));
    scoreMusic->Play(false);
}
