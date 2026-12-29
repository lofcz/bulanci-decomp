#include "CPanel.h"
#include "CBulanek.h"
#include "CWeapon.h"
#include "CDSApp.h"
#include "CBlackView.h"
#include "CBulPicture.h"
#include "CShotCounter.h"
#include "CSpells.h"

#include "CGame.h"
#include "CNumCounter.h"
#include "CStaticText.h"
#include "CDSBitmap.h"
#include "CDSClassRegistry.h"
#include "CDSStaticTexts.h"

int DAT_004af924[4] = { 12, 149, 556, 693 };

// !FUNC 0x0047c200 BEGIN
ClassRegEntry panelClass(0x7ee, &DAT_004b3bac, CPanel::CreateObject);
// !FUNC 0x0047c200 END

// !FUNC 0x0047e460 BEGIN
// VC8 generates the cleanup for panelClass.
// !FUNC 0x0047e460 END

// !FUNC 0x004280f0 BEGIN
CPanel::CPanel(CGame* owner) {
    game = owner;
    IDSStorage* storage = static_cast<CDSApp*>(DAT_004b3b88)->resources;
    CDSImage::RasterRef background(storage->GetResource(0x10075, 0));
    CDSView_AddChild(new CDSBitmap(0, 0, background), 0);
    const CDSImage::Point& size = background->dimensions;
    bounds = CDSRect(0, 600 - size.y, 800, 600);
    resources[0].AssignResource(storage->GetResource(0x100ac, 0));
    resources[1].AssignResource(storage->GetResource(0x100a9, 0));
    CDSImage::RasterRef frame(storage->GetResource(0x10080, 0));
    static CDSColor statusColors[] = { 0, 0xeeeeee };
    uint limit;
    uchar mode = game->GetModeAndScoreLimit(limit);
    CDSImage::RasterRef eliminated(storage->GetResource(0x10016, 0));
    playerCount = game->PlayerCount();
    for (uchar i = 0; i < playerCount; ++i) {
        int left = DAT_004af924[i] + 4;
        CDSView_AddChild(names[i] = new CStaticText(ViewRect(left, 9, left + 88, 22),
            game->GetPlayerName(i), 1, 5, 0x100af), 0);
        CDSView_AddChild(new CDSBitmap(DAT_004af924[i] + 5, 40, frame), 0);
        portraits[i] = new CBulPicture(DAT_004af924[i] + 6, 41, i, 0x1001d);
        portraits[i]->CBulPicture_ApplyTeamPalette(game->GetPlayerColor(i));
        CBulPicture* portrait = portraits[i];
        CDSView_AddChild(portrait, 0);
        eliminatedIndicators[i] = 0;
        if (mode == 2) {
            CDSView_AddChild(eliminatedIndicators[i] = new CDSBitmap(DAT_004af924[i] + 35, 60, eliminated), 0);
            eliminatedIndicators[i]->Hide();
        }
        CDSView_AddChild(new CSpells(DAT_004af924[i] + 6, 41, i), 0);
        const CDSRect& area = portraits[i]->GetBounds();
        CDSView_AddChild(covers[i] = new CBlackView(area), 0);
        covers[i]->SetColor(0x9f9f9f);
        covers[i]->Hide();
        CDSView_AddChild(statusLabels[i] = new CStaticText(area, gameTexts[90], 1, 5, 0x100af), 0);
        statusLabels[i]->CStaticText_SetStyle(&statusColors[0].value, 2);
        statusLabels[i]->customColor = true;
        statusLabels[i]->Hide();
        CDSView_AddChild(ammoLabels[i] = new CShotCounter(area.left, area.bottom + 3), 0);
        CDSView_AddChild(weaponStrips[i] = new CDSBitmap(area.right + 3,
            area.bottom - resources[0]->dimensions.y, resources[0]), 0);
        CDSView_AddChild(scores[i] = new CNumCounter(area.right + 3, area.top,
            game->GetPlayerScoreForMode(i)), 0);
    }
    static CDSColor timerColors[] = { 0, 0, 0x606060, 0x909090 };
    CDsString text;
    CDSView_AddChild(timerLabel = new CStaticText(ViewRect(358, 45, 444, 95), text, 1, 5, 0x100ae), 0);
    timerLabel->CStaticText_SetStyle(&timerColors[0].value, 4);
    EnableEvents(0x600);
}

// !FUNC 0x004280f0 END

// !FUNC 0x004276c0 BEGIN
/* 4276C0-42770F 0004F */
void CPanel::UpdatePlayerScore(uchar slot, bool animate) {
    if (slot < 4) {
        scores[slot]->SetValue(game->GetPlayerScoreForMode(slot), animate);
        if (game->HasReachedDeathLimit(slot) && eliminatedIndicators[slot])
            eliminatedIndicators[slot]->Show();
    }
}
// !FUNC 0x004276c0 END

// !FUNC 0x00427710 BEGIN
/* 427710-42773B 0002B */
void CPanel::SetRoundTimerText(const CDsString& text) {
    timerLabel->SetLabel(text);
}
// !FUNC 0x00427710 END

// !FUNC 0x00427c90 BEGIN
void CPanel::UpdatePlayerAmmoStrip(CBulanek* actor) {
    uchar slot = actor->GetSlot();
    if (slot >= playerCount)
        return;
    CWeapon* weapon = actor->weapon;
    uchar kind = weapon->kind;
    weaponStrips[slot]->SetImage(weapon->primaryImage.image);
    weaponStrips[slot]->Invalidate(NULL, false);
    if (!kind && !actor->GetCurrentWeaponAmmo())
        ammoLabels[slot]->SetEmptyAmmo(actor->reloadProgress, 16);
    else {
        CDSImage::Raster* icon = weapon->secondaryImage.image;
        ammoLabels[slot]->SetAmmo(icon, actor->GetCurrentWeaponAmmo(), game->GetMaxAmmoForKind(kind));
    }
}
// !FUNC 0x00427c90 END

// !FUNC 0x00426ce0 BEGIN
void CPanel::OnEvent(ushort message, uint first, uint second) {
    if (message == 0xe9) {
        for (uchar i = 0; i < playerCount; ++i) {
            if (game->GetPlayerMidGameStatus(game->CGame_FindPlayerSlot(i))) {
                covers[i]->Show();
                statusLabels[i]->Show();
            } else {
                covers[i]->Hide();
                statusLabels[i]->Hide();
            }
        }
    } else {
        CDSView::OnEvent(message, first, second);
    }
}
// !FUNC 0x00426ce0 END

// !FUNC 0x00427510 BEGIN
/* 427510-42758A 0007A */
CPanel::CPanel() {}
// !FUNC 0x00427510 END

// !FUNC 0x00427590 BEGIN
ClassRegEntry* CPanel::GetObjectClassTable() {
    return &panelClass;
}
// !FUNC 0x00427590 END

// !FUNC 0x004275a0 BEGIN
// Compiler-generated IDSEventHandler destructor adjustment.
// !FUNC 0x004275a0 END

// !FUNC 0x004275b0 BEGIN
// Compiler-generated IDSUserData destructor adjustment.
// !FUNC 0x004275b0 END

// !FUNC 0x004275c0 BEGIN
// Compiler-generated IDSStreamable destructor adjustment.
// !FUNC 0x004275c0 END

// !FUNC 0x004275d0 BEGIN
// Generated by VC8 for the implicit virtual destructor.
// !FUNC 0x004275d0 END

// !FUNC 0x00427640 BEGIN
void CPanel::OnShow(uchar shown) {
    CDSView::OnShow(shown);
    if (shown) {
        for (uchar slot = 0; slot < playerCount; ++slot) {
            portraits[slot]->CBulPicture_ApplyTeamPalette(game->GetPlayerColor(slot));
            names[slot]->SetLabel(game->GetPlayerName(slot));
        }
    }
}
// !FUNC 0x00427640 END

// !FUNC 0x00427c10 BEGIN
// Compiler-generated scalar deleting destructor.
// !FUNC 0x00427c10 END


// !FUNC 0x00427ba0 BEGIN
void* __cdecl CPanel::CreateObject() {
    return new CPanel;
}
// !FUNC 0x00427ba0 END

