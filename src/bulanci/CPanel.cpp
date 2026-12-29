#include "CPanel.h"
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
#include "CStaticText.h"
#include "CDSBitmap.h"
#include "CDSClassRegistry.h"
#include "CDSStaticTexts.h"

enum {
    PanelImage = 0x10075, PortraitFrame = 0x10080, PortraitImage = 0x1001d,
    EliminatedImage = 0x10016, PauseOpacity = 0x9f9f9f,
    CenterText = CDSFont::TextStyle::Center | CDSFont::TextStyle::Middle
};

int playerPanelLeft[GameSlot::PlayerCount] = { 12, 149, 556, 693 };

ClassRegEntry panelClass(CPanel::ClassId, &viewClass, CPanel::CreateObject);

CPanel::CPanel(CGame* owner) {
    game = owner;
    IDSStorage* storage = dsApp->resources;
    CDSImage::RasterRef background(storage->GetResource(PanelImage, NULL));
    CDSView_AddChild(new CDSBitmap(0, 0, background), NULL);
    const CDSImage::Point& size = background->dimensions;
    bounds = CDSRect(0, CBulanci::ScreenHeight - size.y, CBulanci::ScreenWidth, CBulanci::ScreenHeight);
    weaponIcons[CWeapon::Pistol].AssignResource(storage->GetResource(CWeapon::PistolIcon, NULL));
    weaponIcons[CWeapon::Shotgun].AssignResource(storage->GetResource(CWeapon::ShotgunIcon, NULL));
    CDSImage::RasterRef frame(storage->GetResource(PortraitFrame, NULL));
    static CDSColor statusColors[] = { 0, 0xeeeeee };
    uint limit;
    uchar mode = game->GetModeAndScoreLimit(limit);
    CDSImage::RasterRef eliminated(storage->GetResource(EliminatedImage, NULL));
    playerCount = game->PlayerCount();
    for (uchar i = 0; i < playerCount; ++i) {
        int left = playerPanelLeft[i] + 4;
        CDSView_AddChild(names[i] = new CStaticText(ViewRect(left, 9, left + 88, 22),
            game->GetPlayerName(i), 1, CenterText, CStaticText::DefaultFont), NULL);
        CDSView_AddChild(new CDSBitmap(playerPanelLeft[i] + 5, 40, frame), NULL);
        portraits[i] = new CBulPicture(playerPanelLeft[i] + 6, 41, i, PortraitImage);
        portraits[i]->CBulPicture_ApplyTeamPalette(game->GetPlayerColor(i));
        CBulPicture* portrait = portraits[i];
        CDSView_AddChild(portrait, NULL);
        eliminatedIndicators[i] = NULL;
        if (mode == CBulanciConfigStore::DeathLimit) {
            CDSView_AddChild(eliminatedIndicators[i] = new CDSBitmap(playerPanelLeft[i] + 35, 60, eliminated), NULL);
            eliminatedIndicators[i]->Hide();
        }
        CDSView_AddChild(new CSpells(playerPanelLeft[i] + 6, 41, i), NULL);
        const CDSRect& area = portraits[i]->GetBounds();
        CDSView_AddChild(pauseCovers[i] = new CBlackView(area), NULL);
        pauseCovers[i]->SetOpacity(PauseOpacity);
        pauseCovers[i]->Hide();
        CDSView_AddChild(pauseLabels[i] = new CStaticText(area, gameTexts[GameText::PauseLabel],
            1, CenterText, CStaticText::DefaultFont), NULL);
        pauseLabels[i]->CStaticText_SetStyle(&statusColors[0].value, 2);
        pauseLabels[i]->customColor = true;
        pauseLabels[i]->Hide();
        CDSView_AddChild(ammoCounters[i] = new CShotCounter(area.left, area.bottom + 3), NULL);
        CDSView_AddChild(weaponStrips[i] = new CDSBitmap(area.right + 3,
            area.bottom - weaponIcons[CWeapon::Pistol]->dimensions.y, weaponIcons[CWeapon::Pistol]), NULL);
        CDSView_AddChild(scores[i] = new CNumCounter(area.right + 3, area.top,
            game->GetPlayerScoreForMode(i)), NULL);
    }
    static CDSColor timerColors[] = { 0, 0, 0x606060, 0x909090 };
    CDsString text;
    CDSView_AddChild(timerLabel = new CStaticText(ViewRect(358, 45, 444, 95), text,
        1, CenterText, CStaticText::ButtonFont), NULL);
    timerLabel->CStaticText_SetStyle(&timerColors[0].value, 4);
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
    uchar kind = weapon->GetKind();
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
            if (game->GetPlayerMidGameStatus(game->CGame_FindPlayerSlot(i))) {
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
    return &panelClass;
}

void CPanel::OnShow(uchar shown) {
    CDSView::OnShow(shown);
    if (shown) {
        for (uchar slot = 0; slot < playerCount; ++slot) {
            portraits[slot]->CBulPicture_ApplyTeamPalette(game->GetPlayerColor(slot));
            names[slot]->SetLabel(game->GetPlayerName(slot));
        }
    }
}

void* __cdecl CPanel::CreateObject() {
    return new CPanel;
}
