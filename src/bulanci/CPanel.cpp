#include "CPanel.h"
#include "GameResource.h"
#include "CBulanek.h"
#include "CWeapon.h"
#include "CDSApp.h"
#include "CBlackView.h"
#include "CBulPicture.h"
#include "CShotCounter.h"
#include "CSpells.h"
#include "CBulanci.h"
#include "CGame.h"
#include "CNumCounter.h"
#include "CControls.h"
#include "CDSBitmap.h"
#include "CDSClassRegistry.h"
#include "CDSStaticTexts.h"

enum {
    PauseOpacity = 0x9f9f9f, TimerShade = 0x606060, TimerHighlight = 0x909090,
    CenterText = CDSFont::TextStyle::Center | CDSFont::TextStyle::Middle,
    NameWidth = 88, FrameLeft = 5, FrameTop = 40, PortraitInset = 1, PanelGap = 3
};

static int playerPanelLeft[GameSlot::PlayerCount] = { 12, 149, 556, 693 };

ClassRegEntry CPanel::classInfo(ClassId, &CDSView::classInfo, CreateObject);

CPanel::CPanel(CGame* owner) {
    game = owner;
    IDSStorage* storage = dsApp->resources;
    CDSImage::RasterRef background(storage->GetResource(GameResource::PanelImage, NULL));
    AddChild(new CDSBitmap(0, 0, background));
    const CDSImage::Point& size = background->dimensions;
    bounds = CDSRect(0, CBulanci::ScreenHeight - size.y, CBulanci::ScreenWidth, CBulanci::ScreenHeight);
    weaponIcons[CWeapon::Pistol].AssignResource(storage->GetResource(GameResource::PistolIcon, NULL));
    weaponIcons[CWeapon::Shotgun].AssignResource(storage->GetResource(GameResource::ShotgunIcon, NULL));
    CDSImage::RasterRef frame(storage->GetResource(GameResource::PortraitFrame, NULL));
    static CDSColor statusColors[] = { 0, ControlColor::Highlight };
    uint limit;
    CBulanciConfigStore::GameType mode = game->GetModeAndScoreLimit(limit);
    CDSImage::RasterRef eliminated(storage->GetResource(GameResource::EliminatedImage, NULL));
    playerCount = game->PlayerCount();
    for (uchar i = 0; i < playerCount; ++i) {
        int left = playerPanelLeft[i] + 4;
        AddChild(names[i] = new CStaticText(ViewRect(left, 9, left + NameWidth, 22), game->GetPlayerName(i),
                                            1, CenterText, GameResource::DefaultFont));
        AddChild(new CDSBitmap(playerPanelLeft[i] + FrameLeft, FrameTop, frame));
        portraits[i] = new CBulPicture(
            playerPanelLeft[i] + FrameLeft + PortraitInset, FrameTop + PortraitInset, i,
            GameResource::PortraitImage);
        portraits[i]->ApplyPlayerPalette(game->GetPlayerColor(i));
        CBulPicture* portrait = portraits[i];
        AddChild(portrait);
        eliminatedIndicators[i] = NULL;
        if (mode == CBulanciConfigStore::DeathLimit) {
            AddChild(eliminatedIndicators[i] = new CDSBitmap(playerPanelLeft[i] + 35, 60, eliminated));
            eliminatedIndicators[i]->Hide();
        }
        AddChild(new CSpells(playerPanelLeft[i] + FrameLeft + PortraitInset, FrameTop + PortraitInset, i));
        const CDSRect& area = portraits[i]->GetBounds();
        AddChild(pauseCovers[i] = new CBlackView(area));
        pauseCovers[i]->SetOpacity(PauseOpacity);
        pauseCovers[i]->Hide();
        AddChild(pauseLabels[i] = new CStaticText(
                     area, gameTexts[GameText::PauseLabel], 1, CenterText, GameResource::DefaultFont));
        pauseLabels[i]->SetColors(&statusColors[0].value, _countof(statusColors));
        pauseLabels[i]->UseGlyphColors();
        pauseLabels[i]->Hide();
        AddChild(ammoCounters[i] = new CShotCounter(area.left, area.bottom + PanelGap));
        AddChild(weaponStrips[i] = new CDSBitmap(
                     area.right + PanelGap, area.bottom - weaponIcons[CWeapon::Pistol]->dimensions.y,
                     weaponIcons[CWeapon::Pistol]));
        AddChild(
            scores[i] = new CNumCounter(area.right + PanelGap, area.top, game->GetPlayerScoreForMode(i)));
    }
    static CDSColor timerColors[CStaticText::StyleColorCount] = { 0, 0, TimerShade, TimerHighlight };
    CDsString text;
    AddChild(timerLabel =
                 new CStaticText(ViewRect(358, 45, 444, 95), text, 1, CenterText, GameResource::ButtonFont));
    timerLabel->SetColors(&timerColors[0].value, CStaticText::StyleColorCount);
    EnableEvents(CDSEventRecord::Notify | CDSEventRecord::Broadcast);
}

void CPanel::UpdatePlayerScore(uchar slot, bool animate) {
    if (slot < GameSlot::PlayerCount) {
        scores[slot]->SetValue(game->GetPlayerScoreForMode(slot), animate);
        if (game->HasReachedDeathLimit(slot) && eliminatedIndicators[slot])
            eliminatedIndicators[slot]->Show();
    }
}

void CPanel::SetRoundTimerText(const CDsString& text) {
    timerLabel->SetLabel(text);
}

void CPanel::UpdatePlayerAmmoStrip(CBulanek* actor) {
    uchar slot = actor->GetSlot();
    if (slot >= playerCount)
        return;
    const CWeapon* weapon = actor->GetWeapon();
    CWeapon::Kind kind = weapon->GetKind();
    weaponStrips[slot]->SetImage(weapon->GetWeaponIcon());
    weaponStrips[slot]->Invalidate(NULL, false);
    if (kind == CWeapon::Pistol && !actor->GetCurrentWeaponAmmo())
        ammoCounters[slot]->SetEmptyAmmo(actor->GetReloadProgress(), CBulanek::ReloadSteps);
    else {
        CDSImage::Raster* icon = weapon->GetAmmoIcon();
        ammoCounters[slot]->SetAmmo(icon, actor->GetCurrentWeaponAmmo(), game->GetMaxAmmoForKind(kind));
    }
}

void CPanel::OnEvent(ushort message, uint first, uint second) {
    if (message == GameEvent::PauseState) {
        for (uchar i = 0; i < playerCount; ++i) {
            if (game->IsPeerPaused(game->FindPeerForPlayer(i))) {
                pauseCovers[i]->Show();
                pauseLabels[i]->Show();
            } else {
                pauseCovers[i]->Hide();
                pauseLabels[i]->Hide();
            }
        }
    } else {
        CDSView::OnEvent(message, first, second);
    }
}

CPanel::CPanel() {}

ClassRegEntry* CPanel::GetObjectClassTable() {
    return &classInfo;
}

void CPanel::OnShow(bool shown) {
    CDSView::OnShow(shown);
    if (shown) {
        for (uchar slot = 0; slot < playerCount; ++slot) {
            portraits[slot]->ApplyPlayerPalette(game->GetPlayerColor(slot));
            names[slot]->SetLabel(game->GetPlayerName(slot));
        }
    }
}

void* __cdecl CPanel::CreateObject() {
    return new CPanel;
}
