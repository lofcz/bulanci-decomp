#include "CGaming.h"
#include "CDSAllocator.h"
#include "CDSVideoPlayer.h"
#include <string.h>
#include "CDSAudioBank.h"
#include "CDSAudioPlayer.h"
#include "CGame.h"
#include "CGameView.h"
#include "CBulanek.h"
#include "CPanel.h"
#include "CDSClassRegistry.h"
#include "CDSRect.h"
#include "CLevelScript.h"
#include "_Globals.h"
#include "CShot.h"
#include <stdlib.h>
#include "CBulanci.h"
#include "CPauseDlg.h"
#include "CAnim.h"
#include "SequenceRef.h"

#include "CTeleportPoint.h"
#include "CDSWavStream.h"
#include "CDSFileStream.h"
#include "CDSException.h"
#include "CLoadingLevel.h"
#include "CMsgDialog.h"

extern CDynPtrArray activePlayers;

static inline CBulanci* App() { return static_cast<CBulanci*>(DAT_004b3b88); }

const int bulletFrameKeys[16] = {
    0x1006e, 0x1006f, 0x10070, 0x1006d,
    0x10018, 0x10019, 0x1001a, 0x10017,
    0x10032, 0x10033, 0x10034, 0x10031,
    0x10050, 0x10051, 0x10052, 0x1004f
};

// !FUNC 0x00418000 BEGIN
/* 418000-4180B3 000B3 */
void CGaming::TriggerLevelScriptSound(uchar slot, int sound) {
    CGameView* entity = CGaming_GetObjectAtSlotSafe(slot);
    if (entity) {
        CDSRect area(0, 0, 0, 0);
        if (entity->GetObjectClassTable()->id == 0x7f0)
            entity->GetWorldCollisionRect(&area);
        else
            area = entity->bounds;
        CDSAudioPlayer::PlayAndRelease(
            CDSAudioBank::TriggerBankSample(1, soundBank, sound, _Globals::ComputeSpatialPan(&area), 0, true), false);
    } else {
        CDSAudioPlayer::PlayAndRelease(
            CDSAudioBank::TriggerBankSample(1, soundBank, sound, 0, 0, true), false);
    }
}
// !FUNC 0x00418000 END

// !FUNC 0x0041f230 BEGIN
/* 41F230-41F347 00117 */
void CGaming::SpawnBulletAndPlaySound(const ShotOrigin& origin, uchar direction, uchar slot, uchar flags,
                                     const RECT* area, const BulletFrameSet* custom) {
    PostEvent(0x200, 0xf4, 0, 0);
    uchar kind = flags & 3;
    if (kind) {
        CShot* shot = new CShot(origin, this, direction, slot, kind - 1, custom);
        shots.Insert(shot, 0, true);
        CGaming_AddEntity(shot, 1);
    }
    int sound;
    switch (flags & 0xf0) {
    case 0x10: sound = 0x15; break;
    case 0x20: sound = 0x0d; break;
    case 0x40: sound = 0x13; break;
    default: return;
    }
    CDSAudioPlayer::PlayAndRelease(
        CDSAudioBank::TriggerBankSample(1, 0, sound, _Globals::ComputeSpatialPan(area), 0, true), false);
}
// !FUNC 0x0041f230 END

// !FUNC 0x00417fb0 BEGIN
/* 417FB0-417FF5 00045 */
void CGaming::RegisterObjectAtSlot(CGameView* entity, uchar slot) {
    if (slot < SlotCount) {
        objects[slot] = entity;
        entity->EnableEvents(0x200);
        entity->slot = slot;
    } else if (entity->slot != 0xff) {
        objects[entity->slot] = 0;
        entity->slot = 0xff;
    }
}
// !FUNC 0x00417fb0 END

// !FUNC 0x00420550 BEGIN
/* 420550-420598 00048 */
void CGaming::InsertVampires() {
    for (int i = 0; i < PlayerCount; ++i) {
        SpawnPlayerAtSlot(static_cast<uchar>(PlayerSlot + i));
        if (i >= 1) {
            CBulanek* actor = static_cast<CBulanek*>(objects[PlayerSlot + i]);
            actor->Hide();
            actor->active = 0;
            UpdateRoundState(actor);
        }
    }
}
// !FUNC 0x00420550 END

// !FUNC 0x004205a0 BEGIN
/* 4205A0-42060E 0006E */
void CGaming::InsertPlayers() {
    CGaming_SetEntityRegisterMode(1);
    uchar count = game->PlayerCount();
    for (uchar slot = 0; slot < count; ++slot)
        SpawnPlayerAtSlot(slot);
    if (count == 1) {
        for (uchar slot = SlotCount - 3; slot < SlotCount; ++slot)
            SpawnPlayerAtSlot(slot);
    }
}
// !FUNC 0x004205a0 END

// !FUNC 0x0041f350 BEGIN
/* 41F350-41F4FC 001AC */
void CGaming::UpdateRoundState(CBulanek* actor) {
    TickPlayerCollisions(actor);
    uchar slot = actor->slot;
    int playerDeaths = actor->deathCount;
    game->SetPlayerDeathCount(slot, playerDeaths);
    uint limit;
    uchar mode = game->GetModeAndScoreLimit(limit);
    if (mode && scorePanel)
        scorePanel->UpdatePlayerScore(slot, true);
    if (mode != 2)
        return;

    CBulanek* leader = 0;
    int fewestDeaths = 99999;
    uchar eliminated = 0;
    for (uchar i = game->PlayerCount(); i; ) {
        --i;
        int deaths = static_cast<CBulanek*>(CGaming_GetObjectAtSlotUnchecked(i))->deathCount;
        if (deaths < fewestDeaths) {
            leader = static_cast<CBulanek*>(CGaming_GetObjectAtSlotUnchecked(i));
            fewestDeaths = leader->deathCount;
        }
        if (deaths >= static_cast<int>(limit))
            ++eliminated;
    }
    if (leader && scorePanel) {
        CDsString text;
        uchar player = leader->slot;
        text.Format(L"\1 %s \n\1 %d ", game->GetPlayerName(player).Buffer(), limit - fewestDeaths);
        scorePanel->SetRoundTimerText(text);
    }
    if (!game->FirstLocalPlayer() && eliminated + 1 >= game->PlayerCount())
        PostEvent(0x100, 0x80cc, 1, 0);
}
// !FUNC 0x0041f350 END

// !FUNC 0x0041f500 BEGIN
/* 41F500-41F5CB 000CB */
void CGaming::SpawnPlayer(uchar slot, int color, int hits, int speed, int weapon) {
    CBulanek* actor = new CBulanek(game, slot, this, 0, color, hits, speed, weapon);
    CGaming_AddEntity(actor, 0xff);
    RegisterObjectAtSlot(actor, slot);
    PlaceAtSafeLocation(actor);
    actor->SetFacingTrack(rand() * 4 / 32768, false);
}
// !FUNC 0x0041f500 END

// !FUNC 0x00420530 BEGIN
/* 420530-420545 00015 */
void CGaming::SpawnPlayerAtSlot(uchar slot) {
    SpawnPlayer(slot, -1, 1, 100, 0);
}
// !FUNC 0x00420530 END

// !FUNC 0x004167e0 BEGIN
/* 4167E0-41680D 0002D */
void CGaming::SendZoneEvent(DangerZoneNode* zone, bool entered) {
    if (zone->owner)
        zone->owner->SendEvent(0x200, entered ? 0xf2 : 0xf3, reinterpret_cast<uint>(zone), 0);
}
// !FUNC 0x004167e0 END

// !FUNC 0x00417c80 BEGIN
/* 417C80-417CD9 00059 */
void CGaming::SetAmbientMode(int mode) {
    ambientMode = mode;
    switch (mode) {
    case 0:
        Scheduler_SetEventDelayMs(0, 25000);
        break;
    case 1:
        Scheduler_SetEventDelayMs(0, 10000);
        break;
    }
    if (Scheduler_GetEventSlot(0)->flags & EventSlot::Suspended)
        Scheduler_ResumeSlot(0, -1);
    Scheduler_SetEventLastFireMs(0, -1);
}
// !FUNC 0x00417c80 END

// !FUNC 0x00417ce0 BEGIN
/* 417CE0-417D17 00037 */
void CGaming::FreeDangerZones() {
    for (int count = dangerZones.size; count; )
        delete static_cast<DangerZoneNode*>(dangerZones.entries[--count]);
    dangerZones.size = 0;
}
// !FUNC 0x00417ce0 END

// !FUNC 0x00417d20 BEGIN
/* 417D20-417DCF 000AF */
void CGaming::DispatchZoneTransition(uint slot, DangerZoneNode* zone, bool entered) {
    uint actor = slot;
    if (slot > 3)
        actor = 0x88 - slot;
    if (entered) {
        zone->state |= 1u << slot;
        if (zone->flags & DangerZoneNode::Script) {
            int args[] = {zone->id, actor};
            script->CallExport(7, 2, args);
        } else {
            SendZoneEvent(zone, true);
        }
    } else {
        zone->state &= ~(1u << slot);
        if (zone->flags & DangerZoneNode::Script) {
            int args[] = {zone->id, actor};
            script->CallExport(8, 2, args);
        } else {
            SendZoneEvent(zone, false);
        }
    }
}
// !FUNC 0x00417d20 END

// !FUNC 0x00417dd0 BEGIN
/* 417DD0-417E39 00069 */
void CGaming::UpdateZoneState(uint slot, bool inside, DangerZoneNode* zone, bool invisible) {
    if (slot > 3) {
        if (!(zone->flags & DangerZoneNode::IncludeOpponents))
            return;
        slot = 0x88 - slot;
    }
    if (inside && (!invisible || (zone->flags & DangerZoneNode::IncludeInvisible))) {
        if (!(zone->state & (1u << slot)))
            DispatchZoneTransition(slot, zone, true);
    } else if (zone->state & (1u << slot)) {
        DispatchZoneTransition(slot, zone, false);
    }
}
// !FUNC 0x00417dd0 END

// !FUNC 0x00418260 BEGIN
/* 418260-418290 00030 */
void CGaming::FireBitmapEvent(CGameView* view, ushort eventId) {
    int args[] = {view->slot, eventId};
    script->CallExport(3, 2, args);
}
// !FUNC 0x00418260 END

// !FUNC 0x00418290 BEGIN
/* 418290-4182C9 00039 */
int CGaming::FireSlotPlacedEvent(uchar slot, uchar owner, uchar direction) {
    int args[] = {slot, owner, direction & 3};
    return script->CallExport(4, 3, args);
}
// !FUNC 0x00418290 END

// !FUNC 0x004182d0 BEGIN
/* 4182D0-4182FD 0002D */
void CGaming::FireSlotDisplacedEvent(uchar slot, uchar owner) {
    int args[] = {slot, owner};
    script->CallExport(5, 2, args);
}
// !FUNC 0x004182d0 END

// !FUNC 0x00419e90 BEGIN
/* 419E90-419F6B 000DB */
void CGaming::CheckTraceAreasForEntity(DangerZoneNode* zone, uint slot, CDSRect* area, bool invisible) {
    if (!objects[slot]->IsVisible()) {
        area->left = -1;
        area->top = -1;
        area->right = -1;
        area->bottom = -1;
    }
    if (zone->flags & DangerZoneNode::RequireContainment) {
        CDSRect combined = zone->bounds;
        combined.Union(*area);
        UpdateZoneState(slot, combined == zone->bounds, zone, invisible);
    } else {
        UpdateZoneState(slot, area->Overlaps(zone->bounds), zone, invisible);
    }
}
// !FUNC 0x00419e90 END

// !FUNC 0x00419f70 BEGIN
/* 419F70-419FCA 0005A */
void CGaming::CheckTraceAreasForSlot(uint slot, DangerZoneNode* zone) {
    CBulanek* actor = static_cast<CBulanek*>(objects[slot]);
    if (actor) {
        CDSRect area(0, 0, 0, 0);
        actor->GetWorldCollisionRect(&area);
        CheckTraceAreasForEntity(zone, slot, &area, actor->invisible);
    }
}
// !FUNC 0x00419f70 END

// !FUNC 0x00419fd0 BEGIN
/* 419FD0-41A01C 0004C */
void CGaming::UpdateTraceAreas(DangerZoneNode* zone) {
    if (next) {
        for (uint slot = game->PlayerCount(); slot; )
            CheckTraceAreasForSlot(--slot, zone);
        for (uint slot = SlotCount; slot > SlotCount - 3; )
            CheckTraceAreasForSlot(--slot, zone);
    }
}
// !FUNC 0x00419fd0 END

// !FUNC 0x0041b4a0 BEGIN
/* 41B4A0-41B500 00060 */
void CGaming::ReleaseDangerZoneNode(DangerZoneNode* zone) {
    if (zone->state) {
        zone->bounds.SetOrigin(-10, -10);
        zone->bounds.SetCorner(-10, -10);
        UpdateTraceAreas(zone);
    }
    int index = dangerZones.IndexOf(zone);
    if (index >= 0)
        dangerZones.RemoveRange(index, 1);
    delete zone;
}
// !FUNC 0x0041b4a0 END

// !FUNC 0x0041f0c0 BEGIN
/* 41F0C0-41F1CF 0010F */
void CGaming::TickPlayerCollisions(CBulanek* actor) {
    InsertEntityByDepth(actor);
    if (actor->IsVisible()) {
        if (actor->IsLocalPlayer()) {
            for (uchar slot = 108; slot > 100; ) {
                --slot;
                if (actor->OverlapsEntity(CGaming_GetObjectAtSlotSafe(slot)))
                    actor->ApplyPickup(0xff, slot);
            }
        }
        if (game->PlayerCount() == 1) {
            if (actor->OverlapsEntity(pickups[0]))
                OnPlayerCollectItem(actor, pickups[0], 0);
            if (actor->OverlapsEntity(pickups[3]))
                OnPlayerCollectItem(actor, pickups[3], 3);
            if (actor->OverlapsEntity(pickups[1]))
                OnPlayerCollectItem(actor, pickups[1], 1);
            if (actor->OverlapsEntity(pickups[2]))
                OnPlayerCollectItem(actor, pickups[2], 2);
        }
    }
    RetestTraceAreasForEntity(actor);
}
// !FUNC 0x0041f0c0 END

// !FUNC 0x00416830 BEGIN
/* 416830-416859 00029 */
void CGaming::SendScriptEvent(uchar slot, ushort message, uint first, uint second) {
    if (slot < SlotCount && objects[slot])
        objects[slot]->SendEvent(0x200, message, first, second);
}
// !FUNC 0x00416830 END

// !FUNC 0x00417e40 BEGIN
/* 417E40-417E76 00036 */
bool CGaming::IsPlayerSlotOccupied(uchar slot) {
    if (slot != 0xff && slot < SlotCount) {
        CGameView* entity = objects[slot];
        if (entity)
            return entity->GetObjectClassTable()->id == 0x7ec;
    }
    return false;
}
// !FUNC 0x00417e40 END

// !FUNC 0x00417e80 BEGIN
/* 417E80-417F35 000B5 */
void CGaming::ResolvePlayerHit(uchar slot, uchar owner, uchar direction, CDSImage::Point* coords, bool notify) {
    if (notify && IsPlayerSlotOccupied(slot))
        game->SendPlayerHit(slot, owner, direction, coords);
    uint credit = 1;
    if (slot != 0xff) {
        if (IsPlayerSlotOccupied(slot) && !notify)
            CGaming_GetObjectAtSlotUnchecked(slot)->SetPosition(coords->x, coords->y);
        SendScriptEvent(slot, 0xd7, (owner << 8) + direction, reinterpret_cast<uint>(&credit));
    }
    if (owner != 0xff && credit)
        SendScriptEvent(owner, 0xd8, slot, 0);
}
// !FUNC 0x00417e80 END

// !FUNC 0x00417f80 BEGIN
/* 417F80-417FAD 0002D */
uchar CGaming::GetWeaponKindAtSlot(uchar slot) {
    if (IsPlayerSlotOccupied(slot))
        return static_cast<CBulanek*>(CGaming_GetObjectAtSlotUnchecked(slot))->GetActiveWeaponKind();
    return 0;
}
// !FUNC 0x00417f80 END

// !FUNC 0x0041a0f0 BEGIN
/* 41A0F0-41A13B 0004B */
bool CGaming::TryGetPlayerCoords(uchar slot, CDSImage::Point* coords) {
    if (IsPlayerSlotOccupied(slot)) {
        if (!static_cast<CBulanek*>(CGaming_GetObjectAtSlotUnchecked(slot))->IsLocalPlayer())
            return false;
        const RECT& rect = CGaming_GetObjectAtSlotUnchecked(slot)->bounds;
        coords->x = rect.left;
        coords->y = rect.top;
    }
    return true;
}
// !FUNC 0x0041a0f0 END

// !FUNC 0x00416860 BEGIN
/* 416860-41689A 0003A */
bool CGaming::CDSView_OnKeyDown(uchar key, bool) {
    if (game->AppendKeyToInputBuffer(key, true))
        return true;
    if (key == 0x1b) {
        game->SetLocalMidGameStatus(1);
        return true;
    }
    return false;
}
// !FUNC 0x00416860 END

// !FUNC 0x004168a0 BEGIN
/* 4168A0-4168B3 00013 */
bool CGaming::CDSView_OnKeyUp(uchar key, bool) {
    return game->AppendKeyToInputBuffer(key, false);
}
// !FUNC 0x004168a0 END

// !FUNC 0x004168d0 BEGIN
/* 4168D0-4168DF 0000F */
CGameView* CGaming::CGaming_GetObjectAtSlotUnchecked(uchar slot) {
    return objects[slot];
}
// !FUNC 0x004168d0 END

// !FUNC 0x004168e0 BEGIN
/* 4168E0-4168EB 0000B */
bool CGaming::CGaming_IsRoundEndTransitionComplete() {
    if (roundEndWait)
        return false;
    return true;
}
// !FUNC 0x004168e0 END

// !FUNC 0x004168f0 BEGIN
/* 4168F0-416933 00043 */
void CGaming::PostRespawnForDeadPlayer() {
    for (int i = 0; i < PlayerCount; ++i) {
        CBulanek* player = static_cast<CBulanek*>(objects[PlayerSlot + i]);
        if (player && player->death) {
            PostEvent(0x200, 0xf6, reinterpret_cast<uint>(player), 0);
            return;
        }
    }
}
// !FUNC 0x004168f0 END

// !FUNC 0x00416940 BEGIN
/* 416940-416969 00029 */
int CGaming::CGaming_CountActiveEntities() {
    int count = 0;
    CGameView** player = objects + PlayerSlot;
    int remaining = PlayerCount;
    do {
        CGameView* view = *player;
        if (view && view->active)
            ++count;
        ++player;
    } while (--remaining);
    return count;
}
// !FUNC 0x00416940 END

// !FUNC 0x00416970 BEGIN
/* 416970-416991 00021 */
int CGaming::CountScriptOpponents() {
    int count = 0;
    CGameView** opponent = objects + OpponentSlot;
    int remaining = PlayerCount;
    do {
        if (*opponent)
            ++count;
        ++opponent;
    } while (--remaining);
    return count;
}
// !FUNC 0x00416970 END

// !FUNC 0x004169a0 BEGIN
/* 4169A0-416A03 00063 */
void CGaming::PostTeamScoreHudEvent(uchar team, uchar player, uchar value) {
    if (team < 3 && scorePanel) {
        entityRoot->SendEvent(0x400, 0xee, (team << 8) + player, value);
        scorePanel->SendEvent(0x400, 0xee, (team << 8) + player, value);
    }
}
// !FUNC 0x004169a0 END

// !FUNC 0x00416a10 BEGIN
/* 416A10-416A68 00058 */
void CGaming::PostOpposingHudEvent(uchar team, uchar player, uchar value) {
    if (scorePanel) {
        scorePanel->SendEvent(0x400, 0xef, (team << 8) + player, value);
        entityRoot->SendEvent(0x400, 0xef, (team << 8) + player, value);
    }
}
// !FUNC 0x00416a10 END

// !FUNC 0x00417f40 BEGIN
/* 417F40-417F74 00034 */
IDSImage* CGaming::LookupBulletFrameStrip(uchar direction, const BulletFrameSet* custom, uchar kind) {
    if (!custom)
        return bulletFrames[direction + kind * 4];
    return static_cast<IDSImage*>(custom->images[direction]->TryCast(0xd));
}
// !FUNC 0x00417f40 END

// !FUNC 0x004180c0 BEGIN
/* 4180C0-4180D4 00014 */
void CGaming::OnRemoteReload(uchar slot) {
    static_cast<CBulanek*>(CGaming_GetObjectAtSlotUnchecked(slot))->CBulanek_ResetAmmoAndPlayReload();
}
// !FUNC 0x004180c0 END

// !FUNC 0x00418300 BEGIN
/* 418300-4183C1 000C1 */
CGameView* CGaming::SpatialQuery(const CDSRect& proposed, const CDSRect& previous, CDSRect* overlap,
                                 bool includePrevious, bool excludeFlagged) {
    CGameView* view = static_cast<CGameView*>(entityRoot->children.GetFirst());
    while (view) {
        if (view->active) {
            view->GetWorldCollisionRect(overlap);
            CDSRect clipped = proposed;
            if (!clipped.Intersect(*overlap).IsEmpty() &&
                (includePrevious || !previous.Overlaps(*overlap)) &&
                (!excludeFlagged || !view->state6A))
                return view;
        }
        view = static_cast<CGameView*>(view->nextSibling());
    }
    return 0;
}
// !FUNC 0x00418300 END

// !FUNC 0x0041f010 BEGIN
/* 41F010-41F02E 0001E */
void CGaming::OnRemotePickup(uchar slot, uchar kind, uchar itemSlot) {
    static_cast<CBulanek*>(CGaming_GetObjectAtSlotUnchecked(slot))->ApplyPickup(kind, itemSlot);
}
// !FUNC 0x0041f010 END

// !FUNC 0x0041f030 BEGIN
/* 41F030-41F048 00018 */
void CGaming::OnRemoteSpecialPickup(uchar slot) {
    static_cast<CBulanek*>(CGaming_GetObjectAtSlotUnchecked(slot))->ApplyPickup(1, 100);
}
// !FUNC 0x0041f030 END

// !FUNC 0x00420510 BEGIN
/* 420510-420530 00020 */
void CGaming::OnRemoteRespawn(uchar slot, uchar direction, const int* position) {
    static_cast<CBulanek*>(CGaming_GetObjectAtSlotUnchecked(slot))->Respawn(true, direction, position);
}
// !FUNC 0x00420510 END

// !FUNC 0x00420a70 BEGIN
/* 420A70-420A84 00014 */
void CGaming::OnRemotePrimaryAction(uchar slot) {
    static_cast<CBulanek*>(CGaming_GetObjectAtSlotUnchecked(slot))->TriggerPrimaryActionAndBroadcast();
}
// !FUNC 0x00420a70 END

// !FUNC 0x00419ca0 BEGIN
/* 419CA0-419D14 00074 */
void CGaming::UnregisterAndRemoveObject(CGameView* entity) {
    if (entity && entity->parent) {
        if (entity == firstEntity)
            firstEntity = static_cast<CGameView*>(entity->nextSibling());
        if (entity == entityEnd)
            entityEnd = entity->nextSibling();
        RegisterObjectAtSlot(entity, 0xff);
        entityRoot->DetachChild(entity);
        entity->gaming = 0;
    }
}
// !FUNC 0x00419ca0 END

// !FUNC 0x00419d60 BEGIN
/* 419D60-419E3A 000DA */
void CGaming::ShowCountdown(ushort seconds) {
    if (seconds >= 1 && seconds <= 5)
        CDSAudioPlayer::PlayAndRelease(
            CDSAudioBank::TriggerBankSample(1, 0, 18, 0, 0, true), false);
    CDsString text;
    text.Assign(seconds);
    if (scorePanel)
        scorePanel->SetRoundTimerText(text);
    if (!game->config.firstLocalPlayer) {
        game->SendCountdown(seconds);
        if (!seconds)
            PostEvent(0x100, 0x80cc, 1, 0);
    }
}
// !FUNC 0x00419d60 END

// !FUNC 0x0041f210 BEGIN
/* 41F210-41F229 00019 */
void CGaming::EquipPlayerWeapon(uchar slot, uchar kind) {
    static_cast<CBulanek*>(CGaming_GetObjectAtSlotUnchecked(slot))->EquipWeapon(kind);
}
// !FUNC 0x0041f210 END

// !FUNC 0x004185a0 BEGIN
/* 4185A0-4185BF 0001F */
void CGaming::ReceiveCustomScriptPayload(IDSStream* stream) {
    int args[] = {reinterpret_cast<int>(stream)};
    script->CallExport(9, 1, args);
}
// !FUNC 0x004185a0 END

// !FUNC 0x004209b0 BEGIN
/* 4209B0-4209EE 0003E */
bool CGaming::DispatchPlayerAction(uchar slot, uchar action, bool pressed) {
    CBulanek* actor = static_cast<CBulanek*>(CGaming_GetObjectAtSlotUnchecked(slot));
    if (actor->CanDispatchPlayerAction(action, pressed)) {
        actor->ApplyAction(action, pressed);
        return true;
    }
    return false;
}
// !FUNC 0x004209b0 END

// !FUNC 0x004209f0 BEGIN
/* 4209F0-420A64 00074 */
void CGaming::ReceivePlayerState(uchar slot, uchar action, const CDSImage::Point& position) {
    CBulanek* actor = static_cast<CBulanek*>(CGaming_GetObjectAtSlotUnchecked(slot));
    if (action < 4) {
        actor->SetPosition(position.x, position.y);
        actor->ApplyAction(action, true);
    } else if (action < 8) {
        actor->ApplyAction(action - 4, false);
        actor->SetPosition(position.x, position.y);
    } else {
        actor->SetFacingTrack(action - 8, false);
        actor->SetPosition(position.x, position.y);
    }
}
// !FUNC 0x004209f0 END

// !FUNC 0x00419d20 BEGIN
/* 419D20-419D60 00040 */
void CGaming::ClearAllEntities() {
    while (CGameView* entity = static_cast<CGameView*>(entityRoot->GetFirstChild())) {
        UnregisterAndRemoveObject(entity);
        entity->ReleaseObject();
    }
}
// !FUNC 0x00419d20 END

// !FUNC 0x00419e40 BEGIN
/* 419E40-419E84 00044 */
void CGaming::RemovePickups() {
    UnregisterAndRemoveObject(pickups[0]);
    UnregisterAndRemoveObject(pickups[1]);
    UnregisterAndRemoveObject(pickups[2]);
    UnregisterAndRemoveObject(pickups[3]);
    SetAmbientMode(0);
}
// !FUNC 0x00419e40 END

// !FUNC 0x0041a270 BEGIN
/* 41A270-41A294 00024 */
void CGaming::ReleasePickup(CAnim*& pickup) {
    if (pickup) {
        UnregisterAndRemoveObject(pickup);
        pickup->ReleaseObject();
        pickup = 0;
    }
}
// !FUNC 0x0041a270 END

// !FUNC 0x0041a2a0 BEGIN
/* 41A2A0-41A2EC 0004C */
void CGaming::RemoveExpiredShots() {
    for (int count = shots.size; count; ) {
        CShot* shot = static_cast<CShot*>(shots.entries[--count]);
        if (shot->IsExpired()) {
            shots.RemoveRange(count, 1);
            UnregisterAndRemoveObject(shot);
            shot->ReleaseObject();
        }
    }
}
// !FUNC 0x0041a2a0 END

// !FUNC 0x0041ab70 BEGIN
/* 41AB70-41AC93 00123 */
CGaming::CGaming() {}
// !FUNC 0x0041ab70 END

// !FUNC 0x0041aca0 BEGIN
/* 41ACA0-41ACA6 00006 */
ClassRegEntry* CGaming::GetObjectClassTable() {
    return &DAT_004b3788;
}
// !FUNC 0x0041aca0 END

// !FUNC 0x0041acb0 BEGIN
// Generated by VC8 for the IDSStreamable destructor adjustment.
// !FUNC 0x0041acb0 END

// !FUNC 0x0041acc0 BEGIN
// Generated by VC8 for the IDSUpdated destructor adjustment.
// !FUNC 0x0041acc0 END

// !FUNC 0x0041acd0 BEGIN
// Generated by VC8 for the IDSEventHandler destructor adjustment.
// !FUNC 0x0041acd0 END

// !FUNC 0x0041ace0 BEGIN
// Generated by VC8 for the IDSUserData destructor adjustment.
// !FUNC 0x0041ace0 END

// !FUNC 0x0041b3b0 BEGIN
void CGaming::RemoveTeleportPoints(CBulanek* actor) {
    int removed = 0;
    for (int i = teleportPoints.size; i; ) {
        CTeleportPoint* point = static_cast<CTeleportPoint*>(teleportPoints.entries[--i]);
        if (point->target == actor) {
            teleportPoints.RemoveRange(i, 1);
            UnregisterAndRemoveObject(point);
            point->ReleaseObject();
            if (++removed == 2)
                break;
        }
    }
}
// !FUNC 0x0041b3b0 END

// !FUNC 0x0041b500 BEGIN
void CGaming::ShowRandomPickup() {
    int roll = rand() * 256 / 32768;
    switch (roll / 64) {
    case 0:
        RegisterEntity(pickups[0]);
        break;
    case 1:
        RegisterEntity(pickups[1]);
        break;
    case 2:
        RegisterEntity(pickups[2]);
        break;
    case 3:
        RegisterEntity(pickups[3]);
        break;
    }
    SetAmbientMode(1);
}
// !FUNC 0x0041b500 END

// !FUNC 0x0041b5a0 BEGIN
/* 41B5A0-41B61A 0007A */
void CGaming::RetestTraceAreasForEntity(CBulanek* actor) {
    if (next) {
        CDSRect area(0, 0, 0, 0);
        actor->GetWorldCollisionRect(&area);
        bool invisible = actor->invisible;
        uint slot = actor->slot;
        for (int count = dangerZones.size; count; ) {
            DangerZoneNode* zone = static_cast<DangerZoneNode*>(dangerZones.entries[--count]);
            CheckTraceAreasForEntity(zone, slot, &area, invisible);
        }
    }
}
// !FUNC 0x0041b5a0 END

// !FUNC 0x0041b620 BEGIN
void CGaming::CollectPauseTimers(CDynPtrArray* entries) {
    if (game->PlayerCount() == 1 && !(Scheduler_GetEventSlot(0)->flags & EventSlot::Suspended))
        PauseEntry::Append(entries, PauseEntry::Timer, Scheduler_GetEventSlot(0));
    if (!game->FirstLocalPlayer() && weaponCount > 2)
        PauseEntry::Append(entries, PauseEntry::Timer, Scheduler_GetEventSlot(1));
    if (!game->FirstLocalPlayer() && Scheduler_GetEventSlot(2) &&
        !(Scheduler_GetEventSlot(2)->flags & EventSlot::Suspended))
        PauseEntry::Append(entries, PauseEntry::Timer, Scheduler_GetEventSlot(2));
}
// !FUNC 0x0041b620 END

// !FUNC 0x0041b850 BEGIN
/* 41B850-41BA51 00201 */
CGaming::~CGaming() {
    if (script)
        script->CallExport(2, 0, 0);
    ReleasePickup(pickups[3]);
    ReleasePickup(pickups[2]);
    ReleasePickup(pickups[1]);
    ReleasePickup(pickups[0]);
    ClearAllEntities();
    FreeDangerZones();
    CDSAudioPlayer::StopAll();
    effectsBank.Reset(0);
}
// !FUNC 0x0041b850 END

// !FUNC 0x0041bee0 BEGIN
// Generated by VC8 for the scalar deleting destructor.
// !FUNC 0x0041bee0 END

// !FUNC 0x0041c140 BEGIN
void CGaming::OnShow(uchar shown) {
    CDSView::OnShow(shown);
    if (shown) {
        script->CallExport(10, 0, 0);
        if (musicPlayer)
            musicPlayer->CDSAudioPlayer_Play(1);
        if (!game->config.firstLocalPlayer && game->round.gameType == 1)
            game->StartCountdown();

        uchar count = game->PlayerCount();
        while (count)
            RetestTraceAreasForEntity(static_cast<CBulanek*>(CGaming_GetObjectAtSlotUnchecked(--count)));
        if (CGaming_GetObjectAtSlotSafe(SlotCount - 1)) {
            for (uchar remaining = 3; remaining; --remaining)
                RetestTraceAreasForEntity(static_cast<CBulanek*>(CGaming_GetObjectAtSlotUnchecked(SlotCount - remaining)));
        }

        if (!game->config.firstLocalPlayer && weaponCount > 2) {
            uint delay = 5000;
            if (game->PlayerCount() == 1)
                delay = 10000;
            Scheduler_RegisterEventSlot(1, delay, EventSlot::TrackTime | EventSlot::Repeat);
        }
        CGame* current = game;
        if (!current->config.firstLocalPlayer && current->FindResourceByName(current->level)->key == 0x10144)
            Scheduler_RegisterEventSlot(2, 7000, EventSlot::TrackTime | EventSlot::Repeat);
    } else if (musicPlayer) {
        musicPlayer->CDSAudioPlayer_Stop(1);
    }
}
// !FUNC 0x0041c140 END

// !FUNC 0x0041c290 BEGIN
/* 41C290-41C525 00295 */
void CGaming::RunPreMatchModal() {
    game->BeginMessageBuffering();
    uchar saved[256];
    memcpy(saved, static_cast<CDSApp*>(DAT_004b3b88)->keyState, sizeof(saved));
    saved[27] = 1;

    CDynPtrArray entries;
    CollectPauseTimers(&entries);
    CGameView* view = static_cast<CGameView*>(entityRoot->GetFirstChild());
    while (view) {
        view->QueuePlayback(&entries);
        view = static_cast<CGameView*>(view->nextSibling());
    }
    game->CollectPauseTimers(&entries);
    CLevelScript* level = static_cast<CLevelScript*>(script);
    level->QueueActiveTimers(&entries);
    for (int i = activePlayers.size; i; ) {
        CDSAudioPlayer* player = static_cast<CDSAudioPlayer*>(activePlayers.entries[--i]);
        if (player->IsActive())
            PauseEntry::Append(&entries, PauseEntry::Audio, player);
    }

    for (int i = entries.size; i; ) {
        PauseEntry* entry = static_cast<PauseEntry*>(entries.entries[i - 1]);
        PauseEntry::Kind kind = entry->kind;
        --i;
        switch (kind) {
        case PauseEntry::Video:
            static_cast<CDSVideoPlayer*>(entry->target)->SuspendClock();
            break;
        case PauseEntry::Timer: {
            IDSUpdated::EventSlot* slot = static_cast<IDSUpdated::EventSlot*>(entry->target);
            slot->owner->Scheduler_SuspendSlot(slot->index);
            break;
        }
        case PauseEntry::Audio: {
            CDSAudioPlayer* player = static_cast<CDSAudioPlayer*>(entry->target);
            player->AddRef();
            player->CDSAudioPlayer_Stop(0);
            break;
        }
        }
    }

    uint pausedAt = DAT_004b3bd8;
    static_cast<CBulanci*>(DAT_004b3b88)->cursor = 1;
    RefreshInputChainCursor();
    pauseAudio->CDSAudioPlayer_Play(1);
    pauseDialog->CDSView_DoModal(0);
    pauseAudio->CDSAudioPlayer_Stop(1);
    static_cast<CBulanci*>(DAT_004b3b88)->cursor = 0;
    RefreshInputChainCursor();

    for (int i = entries.size; i; ) {
        PauseEntry* entry = static_cast<PauseEntry*>(entries.entries[--i]);
        switch (entry->kind) {
        case PauseEntry::Video:
            static_cast<CDSVideoPlayer*>(entry->target)->ResumeClock();
            break;
        case PauseEntry::Timer: {
            IDSUpdated::EventSlot* slot = static_cast<IDSUpdated::EventSlot*>(entry->target);
            slot->owner->Scheduler_ResumeSlot(slot->index, pausedAt);
            break;
        }
        case PauseEntry::Audio: {
            CDSAudioPlayer* player = static_cast<CDSAudioPlayer*>(entry->target);
            player->ResumePlayback();
            player->ReleaseObject();
            break;
        }
        }
        DAT_004b7c94.Free(entry);
    }

    static_cast<CDSApp*>(DAT_004b3b88)->SyncKeyLatchAfterModal(saved);
    game->DrainRecordedNetMessages();
}
// !FUNC 0x0041c290 END

// !FUNC 0x0041d5f0 BEGIN
/* 41D5F0-41D6DA 000EA */
void CGaming::CDSApp_RouteSyntheticCloseEvent(ushort message, uint first, uint second) {
    if (message & 0x8000) {
        if (pendingCloseCommand == 0xffff) {
            pendingCloseCommand = message;
            game->EndRound(message == 0x8004 || first != 0, message);
            ++roundEndWait;
            CDSAudioPlayer::PlayAndRelease(
                CDSAudioBank::TriggerBankSample(1, 0, 17, 0, this, true), false);
            while (!CGaming_IsRoundEndTransitionComplete())
                static_cast<CDSApp*>(DAT_004b3b88)->PumpTick();
            EndModal(pendingCloseCommand);
        } else if (message == 0x8004) {
            pendingCloseCommand = message;
        }
    } else if (message == 0xed && pendingCloseCommand == 0xffff) {
        RunPreMatchModal();
    } else {
        CDSView::CDSApp_RouteSyntheticCloseEvent(message, first, second);
    }
}
// !FUNC 0x0041d5f0 END

// !FUNC 0x0041f050 BEGIN
void CGaming::OnTimer(uint index) {
    if (index == 0) {
        switch (ambientMode) {
        case 0:
            ShowRandomPickup();
            break;
        case 1:
            RemovePickups();
            break;
        }
    } else if (index == 1) {
        if (rand() * 101 / 32768 < 80)
            SpawnRandomPickup();
    } else if (index == 2) {
        PostRespawnForDeadPlayer();
    }
}
// !FUNC 0x0041f050 END

// !FUNC 0x00420480 BEGIN
void CGaming::RespawnPlayer(CBulanek* actor) {
    static bool respawningExtraPlayer;
    actor->Respawn(false, rand() * 4 / 32768, 0);
    RetestTraceAreasForEntity(actor);
    if (!respawningExtraPlayer && actor->slot >= PlayerSlot && actor->slot < OpponentSlot &&
        rand() * 3 / 32768 == 0) {
        respawningExtraPlayer = true;
        int count = CGaming_CountActiveEntities();
        if (count < PlayerCount)
            RespawnPlayer(static_cast<CBulanek*>(objects[PlayerSlot + count]));
        respawningExtraPlayer = false;
    }
}
// !FUNC 0x00420480 END

// !FUNC 0x004206a0 BEGIN
void CGaming::OnEvent(ushort message, uint first, uint second) {
    switch (message) {
    case 1:
        --roundEndWait;
        break;
    case 0xe1:
        pauseDialog->SendEvent(0x400, 0xe1, first, second);
        break;
    case 0xe9:
        if (pendingCloseCommand == 0xffff) {
            pauseDialog->SendEvent(0x200, 0xe9, first, second);
            if (scorePanel)
                scorePanel->SendEvent(0x200, 0xe9, first, second);
        }
        break;
    case 0xf4:
        RemoveExpiredShots();
        break;
    case 0xf5:
        RemoveTeleportPoints(reinterpret_cast<CBulanek*>(first));
        break;
    case 0xf6:
        RespawnPlayer(reinterpret_cast<CBulanek*>(first));
        break;
    case 9:
        game->SetLocalMidGameStatus(1);
        break;
    default:
        CDSView::OnEvent(message, first, second);
    }
}
// !FUNC 0x004206a0 END

// !FUNC 0x004180e0 BEGIN
/* 4180E0-418255 00175 */
void CGaming::UpdateScoreHud(CBulanek* actor) {
    uchar slot = actor->GetSlot();
    int score = actor->score;
    game->CopyScoreBlockToSlot(slot, score, actor->scoreBySlot);
    uint limit;
    uchar mode = game->GetModeAndScoreLimit(limit);
    if (mode != 2 && scorePanel)
        scorePanel->UpdatePlayerScore(slot, true);
    if (mode != 0)
        return;

    CBulanek* leader = 0;
    int best = 0;
    for (uchar i = game->PlayerCount(); i; ) {
        --i;
        if (static_cast<CBulanek*>(CGaming_GetObjectAtSlotUnchecked(i))->score > best) {
            leader = static_cast<CBulanek*>(CGaming_GetObjectAtSlotUnchecked(i));
            best = leader->score;
        }
    }
    if (leader == actor && scorePanel) {
        CDsString text;
        text.Format(L"\x01 %s \n\x01 %d ", game->GetPlayerName(slot).Buffer(), best);
        scorePanel->SetRoundTimerText(text);
        if (!game->FirstLocalPlayer() && static_cast<uint>(best) == limit)
            PostEvent(0x100, 0x80cc, 1, 0);
    }
}
// !FUNC 0x004180e0 END

// !FUNC 0x004183d0 BEGIN
/* 4183D0-41849C 000CC */
int CGaming::CExplosion_CollectEntitiesInBlastRect(const RECT* area, CGameView** hits, char excludeFlagged) {
    CDSRect collision(0, 0, 0, 0);
    int count = 0;
    CGameView* view = static_cast<CGameView*>(entityRoot->children.GetFirst());
    while (view) {
        if (view->active) {
            view->GetWorldCollisionRect(&collision);
            CDSRect clipped(area->left, area->top, area->right, area->bottom);
            if (!clipped.Intersect(collision).IsEmpty()) {
                // Q14: VC8 merges the filtered and unfiltered inserts at 41846A.
                if (!excludeFlagged)
                    hits[count++] = view;
                else if (!view->state6A)
                    hits[count++] = view;
            }
        }
        view = static_cast<CGameView*>(view->nextSibling());
    }
    return count;
}
// !FUNC 0x004183d0 END

// !FUNC 0x004184a0 BEGIN
/* 4184A0-418595 000F5 */
void CGaming::InsertEntityByDepth(CGameView* entity) {
    int depth = entity->GetSpatialBucketKey();
    CGameView* anchor = 0;
    CGameView* current = entity;
    while (current != firstEntity) {
        current = static_cast<CGameView*>(current->previousSibling());
        if (current->GetSpatialBucketKey() <= depth)
            break;
        anchor = current;
    }
    if (anchor) {
        if (anchor == firstEntity)
            firstEntity = entity;
        entity->MoveBefore(anchor);
        return;
    }
    current = static_cast<CGameView*>(entity->nextSibling());
    while (current != entityEnd && current->GetSpatialBucketKey() < depth) {
        anchor = current;
        current = static_cast<CGameView*>(current->nextSibling());
    }
    if (anchor) {
        if (entity == firstEntity)
            firstEntity = static_cast<CGameView*>(entity->nextSibling());
        entity->MoveAfter(anchor);
    }
}
// !FUNC 0x004184a0 END

// !FUNC 0x0041a020 BEGIN
/* 41A020-41A0BC 0009C */
void CGaming::OnPlayerCollectItem(CBulanek* actor, CGameView* item, uint kind) {
    UnregisterAndRemoveObject(item);
    actor->SendTeamScoreOnCollect(kind);
    int sound = 0x22;
    if (!actor->slot) {
        switch (kind) {
        case 0: sound = 0x20; break;
        case 3: sound = 0x1f; break;
        case 1: sound = 0x23; break;
        case 2: sound = 0x21; break;
        }
    }
    CDSAudioPlayer::PlayAndRelease(
        CDSAudioBank::TriggerBankSample(1, 0, sound, _Globals::ComputeSpatialPan(&actor->bounds), 0, true), false);
    SetAmbientMode(0);
}
// !FUNC 0x0041a020 END

// !FUNC 0x0041a140 BEGIN
/* 41A140-41A266 00126 */
void CGaming::PlaceAtSafeLocation(CGameView* actor) {
    CDSRect previous(0, 0, 0, 0);
    CDSRect overlap(0, 0, 0, 0);
    int width, height;
    if (actor->active) {
        actor->GetWorldCollisionRect(&previous);
        width = previous.right - previous.left;
        height = previous.bottom - previous.top;
    } else {
        width = actor->bounds.right - actor->bounds.left;
        height = actor->bounds.bottom - actor->bounds.top;
    }
    for (;;) {
        int y = rand() * (516 - height) / 32768;
        int x = rand() * (801 - width) / 32768;
        // Q14: The placement test builds the vertical span first, then translates it horizontally.
        RECT column = {0, y, width, y + height};
        CDSRect proposed(column.left + x, column.top, column.right + x, column.bottom);
        if (SpatialQuery(proposed, proposed, &overlap, true, false))
            continue;
        if (actor->active) {
            overlap.TopLeft().Set(actor->bounds.TopLeft());
            overlap.TopLeft().Offset(proposed.left - previous.left, proposed.top - previous.top);
            actor->SetPosition(overlap.left, overlap.top);
        } else {
            actor->SetPosition(proposed.left, proposed.top);
        }
        return;
    }
}
// !FUNC 0x0041a140 END

// !FUNC 0x0041b390 BEGIN
/* 41B390-41B3AD 0001D */
void CGaming::RegisterEntity(CGameView* entity) {
    CGaming_AddEntity(entity, 1);
    PlaceAtSafeLocation(entity);
}
// !FUNC 0x0041b390 END

// !FUNC 0x0041cfb0 BEGIN
/* 41CFB0-41D08D 000DD */
void CGaming::CreateAnimation(CAnim** result, uint resourceId, bool registerEntity) {
    CDSObject* resource = App()->GetGame()->GetResource(resourceId);
    SequenceRef sequence(resource);
    *result = new CAnim(0, 0, sequence.source, 3);
    (*result)->SetDepthOffset(0);
    if (registerEntity)
        RegisterEntity(*result);
}
// !FUNC 0x0041cfb0 END

// !FUNC 0x0041d090 BEGIN
/* 41D090-41D240 001B0 */
bool CGaming::CreateTeleportPair(CBulanek* actor, int x, int y, bool force) {
    CDSRect previous(0, 0, 0, 0), proposed(0, 0, 0, 0), overlap(0, 0, 0, 0);
    if (x != -1) {
        actor->GetWorldCollisionRect(&previous);
        int height = previous.bottom - previous.top;
        CDSImage::Point pos(x, y);
        proposed.SetCorner(pos.x + (previous.right - previous.left), pos.y + height);
        proposed.SetOrigin(pos);
        if (!force) {
            CGameView* hit = SpatialQuery(proposed, proposed, &overlap, true, false);
            if (hit)
                return false;
        }
    }

    CTeleportPoint* source = new CTeleportPoint(actor, this, true);
    teleportPoints.Insert(source, 0, true);
    CGaming_AddEntity(source, 1);
    CTeleportPoint* destination = new CTeleportPoint(actor, this, false);
    teleportPoints.Insert(destination, 0, true);
    CGaming_AddEntity(destination, 0xff);
    if (x == -1) {
        PlaceAtSafeLocation(destination);
    } else {
        destination->GetWorldCollisionRect(&previous);
        destination->OffsetRectAndAdapt(x - previous.left, y - previous.top);
    }
    return true;
}
// !FUNC 0x0041d090 END

// !FUNC 0x0041a2f0 BEGIN
/* 41A2F0-41A38D 0009D */
int CGaming::CExplosion_CollectLandminesInBlastRect(const RECT* area, CGameView** hits) {
    int count = 0;
    CGameView* view = static_cast<CGameView*>(entityRoot->children.GetFirst());
    while (view) {
        if (view->GetObjectClassTable()->id == 0x816) {
            CDSRect clipped = view->bounds;
            if (!clipped.Intersect(*area).IsEmpty())
                hits[count++] = view;
        }
        view = static_cast<CGameView*>(view->nextSibling());
    }
    return count;
}
// !FUNC 0x0041a2f0 END

// !FUNC 0x0041a390 BEGIN
/* 41A390-41A441 000B1 */
void CGaming::CGaming_AddEntity(CGameView* entity, uchar slot) {
    if (slot != 0xff)
        CGaming_SetEntityRegisterMode(slot);
    entity->gaming = this;
    switch (registerMode) {
    case 2:
        entityRoot->CDSView_AddChild(entity, 0);
        if (!entityEnd)
            entityEnd = entity;
        if (!firstEntity)
            firstEntity = entity;
        break;
    case 1:
        entityRoot->CDSView_AddChild(entity, entityEnd);
        if (!firstEntity || !firstEntity->state68)
            firstEntity = entity;
        InsertEntityByDepth(entity);
        break;
    case 0:
        entityRoot->CDSView_AddChild(entity, firstEntity);
        break;
    }
}
// !FUNC 0x0041a390 END

// !FUNC 0x0041b420 BEGIN
/* 41B420-41B4A0 00080 */
DangerZoneNode* CGaming::AppendDangerZoneNode(uint id, const CDSRect* area, uint flags, CGameView* owner) {
    DangerZoneNode* zone = new DangerZoneNode;
    zone->bounds = *area;
    zone->state = 0;
    zone->id = id;
    zone->flags = flags;
    zone->owner = owner;
    if (owner)
        owner->EnableEvents(0x200);
    dangerZones.Insert(zone, 0, true);
    UpdateTraceAreas(zone);
    return zone;
}
// !FUNC 0x0041b420 END

// !FUNC 0x0041b6d0 BEGIN
void CGaming::LoadBackgroundMusic(const CDsString& path) {
    try {
        CDSStreamRef file(path.OpenFile(1));
        CDSStreamReference<CDSWavStream> wav(new CDSWavStream);
        wav->Deserialize(file);
        musicSource.Reset(wav);
        musicSource->AddRef();
        musicPlayer.Reset(new CDSAudioPlayer);
        musicPlayer->CDSAudioPlayer_Init(musicSource, 0, 0, 2);
    } catch (CDSException*) {
        musicSource.Clear();
        musicPlayer.Clear();
        throw;
    }
}
// !FUNC 0x0041b6d0 END

// !FUNC 0x0041d2e0 BEGIN
/* 41D2E0-41D5E2 00302 */
void CGaming::LoadLevelMusic() {
    preface = 0;
    if (!musicId)
        return;

    CDsString path;
    path.Format(L"%s%s.tmp", CDsString::TempDirectory(), App()->GetGame()->level);
    if (CDsString::IsFile(path.c_str())) {
        try {
            LoadBackgroundMusic(path);
            return;
        } catch (CDSException* error) {
            error->ReleaseObject();
        }
    }

    CLoadingLevel loading;
    bool attached = false;
    try {
        DAT_004b3b88->CDSView_AddChild(&loading, 0);
        attached = true;
        static_cast<CDSApp*>(DAT_004b3b88)->FrameBody();
        CDSObject* object = App()->GetGame()->GetResource(musicId);
        CDSStreamReference<IDSAudioSource> source(object, DAT_004b83c0);
        bool opened = false;
        void* handle;
        try {
            CDSStreamRef file(path.OpenFile(10));
            file->WriteBytes(&source->format, sizeof(source->format));
            uint remaining = source->format.length;
            handle = source->Open();
            opened = true;
            uchar buffer[0x4000];
            while (remaining) {
                uint size = remaining < sizeof(buffer) ? remaining : sizeof(buffer);
                source->Read(&handle, buffer, size);
                file->WriteBytes(buffer, size);
                remaining -= size;
                loading.SetProgress(source->format.length - remaining, source->format.length);
                static_cast<CDSApp*>(DAT_004b3b88)->PollEventsAndRunFrame();
            }
            opened = false;
            source->Close(handle);
            file.Reset(0);
        } catch (CDSException*) {
            if (opened)
                source->Close(handle);
            throw;
        }
        attached = false;
        DAT_004b3b88->DetachChild(&loading);
        LoadBackgroundMusic(path);
    } catch (CDSException* error) {
        if (attached)
            DAT_004b3b88->DetachChild(&loading);
        CMsgDialog::ShowModal(error->CDSException_GetMessageW());
        error->ReleaseObject();
    }
}
// !FUNC 0x0041d2e0 END

// !FUNC 0x0041ba60 BEGIN
void CGaming::SetMusicAndSoundBank(uint music, uint bank) {
    musicId = music;
    if (bank != 0) {
        soundBank.Reset(reinterpret_cast<CDSAudioBank*>(static_cast<CBulanci*>(DAT_004b3b88)->game.GetResource(bank)));
    }
}
// !FUNC 0x0041ba60 END

// !FUNC 0x0041ff90 BEGIN
/* 41FF90-420476 004E6 */
CGaming::CGaming(CGame* owner) {
    bounds.SetOrigin(0, 0);
    bounds.SetCorner(800, 600);
    memset(objects, 0, sizeof(objects));
    game = owner;
    unknown30C = 0;
    musicEnabled = true;
    entityEnd = 0;
    firstEntity = 0;
    pendingCloseCommand = 0xffff;
    EnableEvents(0x77f);
    options |= Focusable;
    srand(game->RandomSeed());
    weaponCount = 2;
    if (owner->config.committed && owner->round.field19D == 1)
        weaponCount = 6;
    IDSStorage* resources = static_cast<CDSApp*>(DAT_004b3b88)->resources;
    roundEndWait = 0;
    pauseAudio.Reset(CBulanci::CreateAudioPlayerFromResource(2, 0x1014b, 0, 0, false));
    effectsBank.Reset(reinterpret_cast<CDSAudioBank*>(resources->GetResource(0x10003, 0)));
    for (int i = 0; i < 16; ++i) {
        CDSObject* resource = resources->GetResource(bulletFrameKeys[i], 0);
        CDSImage::RasterRef& frame = bulletFrames[i];
        if (frame.image)
            frame.image->Release();
        if (resource)
            frame.image = static_cast<IDSImage*>(resource->CheckedCast(DAT_004b8268.id));
    }
    musicId = 0;
    pickups[0] = 0;
    pickups[1] = 0;
    pickups[2] = 0;
    pickups[3] = 0;
    ambientMode = 0;
    entityRoot = new CDSView(CDSRect(0, 0, 800, 515));
    entityRoot->EnableEvents(0x400);
    scorePanel = 0;
    CGame* current = game;
    uint levelKey = current->FindResourceByName(current->level)->key;
    CBulanci* app = static_cast<CBulanci*>(DAT_004b3b88);
    script.Reset(reinterpret_cast<CLevelScript*>(app->GetGame()->GetResource(levelKey)));
    script->Detach();
    script->Bind(this, game);
    script->CallExport(1, 0, 0);
    try {
        if (weaponCount == 2)
            SpawnSpecialPickupIfAllowed(true);
        if (game->PlayerCount() == 1) {
            CreateAnimation(&pickups[0], 0x10125, false);
            CreateAnimation(&pickups[1], 0x10126, false);
            CreateAnimation(&pickups[2], 0x100dd, false);
            CreateAnimation(&pickups[3], 0x100dc, false);
            Scheduler_RegisterEventSlot(0, 0, EventSlot::TrackTime | EventSlot::Repeat);
            SetAmbientMode(0);
        }
        CDSView_AddChild(GetEntityRoot(), 0);
        scorePanel = new CPanel(game);
        CDSView_AddChild(scorePanel, 0);
        for (uchar slot = 0; slot < game->PlayerCount(); ++slot)
            scorePanel->UpdatePlayerAmmoStrip(static_cast<CBulanek*>(CGaming_GetObjectAtSlotUnchecked(slot)));
    } catch (CDSException*) {
        entityRoot->ReleaseObject();
        FreeDangerZones();
        throw;
    }
    pauseDialog = new CPauseDlg(game);
    CDSView_AddChild(pauseDialog, 0);
}
// !FUNC 0x0041ff90 END

// !FUNC 0x0041be70 BEGIN
/* 41BE70-41BED7 00067 */
void* CGaming::CreateObject() {
    return new CGaming;
}
// !FUNC 0x0041be70 END

// !FUNC 0x0041f1d0 BEGIN
/* 41F1D0-41F20B 0003B */
void CGaming::SpawnSpecialPickupIfAllowed(bool force) {
    if (!force && game->FirstLocalPlayer())
        return;
    if (weaponCount == 2 && game->PlayerCount() == 1)
        return;
    SpawnPickupAndBroadcast(1);
}
// !FUNC 0x0041f1d0 END

// !FUNC 0x0047bc00 BEGIN
ClassRegEntry DAT_004b3788(0x7ed, &DAT_004b3bac, CGaming::CreateObject);
// !FUNC 0x0047bc00 END

// !FUNC 0x0047e240 BEGIN
// Compiler-generated cleanup for DAT_004b3788.
// !FUNC 0x0047e240 END

// !FUNC 0x0047bc30 BEGIN
CDSInterfaceLink gamingUpdatedLink(&DAT_004b3788, &DAT_004b7c40,
    CastClassInterface<CGaming, IDSUpdated>);
// !FUNC 0x0047bc30 END

// !FUNC 0x0047e250 BEGIN
// Compiler-generated cleanup for gamingUpdatedLink.
// !FUNC 0x0047e250 END

