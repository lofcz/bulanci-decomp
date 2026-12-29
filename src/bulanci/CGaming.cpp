#include "CGaming.h"
#include "CDSAllocator.h"
#include "CDSVideoPlayer.h"
#include <string.h>
#include "CDSAudioBank.h"
#include "CDSAudioPlayer.h"
#include "CGame.h"
#include "CGameView.h"
#include "CBulanek.h"
#include "CObstacle.h"
#include "CMina.h"
#include "CWeapon.h"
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

static inline CBulanci* App() { return static_cast<CBulanci*>(dsApp); }

const int bulletFrameKeys[16] = {
    0x1006e, 0x1006f, 0x10070, 0x1006d,
    0x10018, 0x10019, 0x1001a, 0x10017,
    0x10032, 0x10033, 0x10034, 0x10031,
    0x10050, 0x10051, 0x10052, 0x1004f
};

// !FUNC 0x00418000 BEGIN
void CGaming::TriggerLevelScriptSound(uchar slot, int sound) {
    CGameView* entity = CGaming_GetObjectAtSlotSafe(slot);
    if (entity) {
        CDSRect area(0, 0, 0, 0);
        if (entity->GetObjectClassTable()->id == CObstacle::ClassId)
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
void CGaming::SpawnBulletAndPlaySound(const ShotOrigin& origin, uchar direction, uchar slot, uchar flags,
                                     const RECT* area, const BulletFrameSet* custom) {
    PostEvent(CDSEventRecord::Notify, GameEvent::RemoveExpiredShots, 0, 0);
    uchar kind = flags & 3;
    if (kind) {
        CShot* shot = new CShot(origin, this, direction, slot, kind - 1, custom);
        shots.Insert(shot, 0, true);
        CGaming_AddEntity(shot, GameLayer::ByDepth);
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
void CGaming::RegisterObjectAtSlot(CGameView* entity, uchar slot) {
    if (slot < GameSlot::Count) {
        objects[slot] = entity;
        entity->EnableEvents(CDSEventRecord::Notify);
        entity->slot = slot;
    } else if (entity->slot != GameSlot::None) {
        objects[entity->slot] = 0;
        entity->slot = GameSlot::None;
    }
}
// !FUNC 0x00417fb0 END

// !FUNC 0x00420550 BEGIN
void CGaming::InsertVampires() {
    for (int i = 0; i < GameSlot::PlayerCount; ++i) {
        SpawnPlayerAtSlot(static_cast<uchar>(GameSlot::Vampire + i));
        if (i >= 1) {
            CBulanek* actor = static_cast<CBulanek*>(objects[GameSlot::Vampire + i]);
            actor->Hide();
            actor->active = false;
            UpdateRoundState(actor);
        }
    }
}
// !FUNC 0x00420550 END

// !FUNC 0x004205a0 BEGIN
void CGaming::InsertPlayers() {
    CGaming_SetEntityRegisterMode(GameLayer::ByDepth);
    uchar count = game->PlayerCount();
    for (uchar slot = 0; slot < count; ++slot)
        SpawnPlayerAtSlot(slot);
    if (count == 1) {
        for (uchar slot = GameSlot::Bot; slot < GameSlot::Count; ++slot)
            SpawnPlayerAtSlot(slot);
    }
}
// !FUNC 0x004205a0 END

// !FUNC 0x0041f350 BEGIN
void CGaming::UpdateRoundState(CBulanek* actor) {
    TickPlayerCollisions(actor);
    uchar slot = actor->slot;
    int playerDeaths = actor->deathCount;
    game->SetPlayerDeathCount(slot, playerDeaths);
    uint limit;
    uchar mode = game->GetModeAndScoreLimit(limit);
    if (mode != CBulanciConfigStore::ScoreLimit && scorePanel)
        scorePanel->UpdatePlayerScore(slot, true);
    if (mode != CBulanciConfigStore::DeathLimit)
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
        PostEvent(CDSEventRecord::Command, GameEvent::RoundComplete, 1, 0);
}
// !FUNC 0x0041f350 END

// !FUNC 0x0041f500 BEGIN
void CGaming::SpawnPlayer(uchar slot, int color, int hits, int speed, int weapon) {
    CBulanek* actor = new CBulanek(game, slot, this, 0, color, hits, speed, weapon);
    CGaming_AddEntity(actor, GameLayer::Current);
    RegisterObjectAtSlot(actor, slot);
    PlaceAtSafeLocation(actor);
    actor->SetFacingTrack(rand() * 4 / 32768, false);
}
// !FUNC 0x0041f500 END

// !FUNC 0x00420530 BEGIN
void CGaming::SpawnPlayerAtSlot(uchar slot) {
    SpawnPlayer(slot, -1, 1, 100, 0);
}
// !FUNC 0x00420530 END

// !FUNC 0x004167e0 BEGIN
void CGaming::SendZoneEvent(DangerZoneNode* zone, bool entered) {
    if (zone->owner)
        zone->owner->SendEvent(CDSEventRecord::Notify, entered ? GameEvent::EnterZone : GameEvent::LeaveZone, reinterpret_cast<uint>(zone), 0);
}
// !FUNC 0x004167e0 END

// !FUNC 0x00417c80 BEGIN
void CGaming::SetAmbientMode(int mode) {
    bonusState = mode;
    switch (mode) {
    case WaitingForBonus:
        Scheduler_SetEventDelayMs(BonusTimer, 25000);
        break;
    case BonusVisible:
        Scheduler_SetEventDelayMs(BonusTimer, 10000);
        break;
    }
    if (Scheduler_GetEventSlot(BonusTimer)->IsSuspended())
        Scheduler_ResumeSlot(BonusTimer, EventSlot::Now);
    Scheduler_SetEventLastFireMs(BonusTimer, EventSlot::Now);
}
// !FUNC 0x00417c80 END

// !FUNC 0x00417ce0 BEGIN
void CGaming::FreeDangerZones() {
    for (int count = dangerZones.size; count; )
        delete static_cast<DangerZoneNode*>(dangerZones.entries[--count]);
    dangerZones.size = 0;
}
// !FUNC 0x00417ce0 END

// !FUNC 0x00417d20 BEGIN
void CGaming::DispatchZoneTransition(uint slot, DangerZoneNode* zone, bool entered) {
    uint actor = slot;
    if (slot > GameSlot::LastPlayer)
        actor = 0x88 - slot;
    if (entered) {
        zone->state |= 1u << slot;
        if (zone->flags & DangerZoneNode::Script) {
            int args[] = {zone->id, actor};
            script->CallExport(LevelEvent::EnterZone, 2, args);
        } else {
            SendZoneEvent(zone, true);
        }
    } else {
        zone->state &= ~(1u << slot);
        if (zone->flags & DangerZoneNode::Script) {
            int args[] = {zone->id, actor};
            script->CallExport(LevelEvent::LeaveZone, 2, args);
        } else {
            SendZoneEvent(zone, false);
        }
    }
}
// !FUNC 0x00417d20 END

// !FUNC 0x00417dd0 BEGIN
void CGaming::UpdateZoneState(uint slot, bool inside, DangerZoneNode* zone, bool invisible) {
    if (slot > GameSlot::LastPlayer) {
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
void CGaming::FireBitmapEvent(CGameView* view, ushort eventId) {
    int args[] = {view->slot, eventId};
    script->CallExport(LevelEvent::Bitmap, 2, args);
}
// !FUNC 0x00418260 END

// !FUNC 0x00418290 BEGIN
int CGaming::FireSlotPlacedEvent(uchar slot, uchar owner, uchar direction) {
    int args[] = {slot, owner, direction & 3};
    return script->CallExport(LevelEvent::Hit, 3, args);
}
// !FUNC 0x00418290 END

// !FUNC 0x004182d0 BEGIN
void CGaming::FireSlotDisplacedEvent(uchar slot, uchar victim) {
    int args[] = {slot, victim};
    script->CallExport(LevelEvent::Kill, 2, args);
}
// !FUNC 0x004182d0 END

// !FUNC 0x00419e90 BEGIN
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
void CGaming::UpdateTraceAreas(DangerZoneNode* zone) {
    if (next) {
        for (uint slot = game->PlayerCount(); slot; )
            CheckTraceAreasForSlot(--slot, zone);
        for (uint slot = GameSlot::Count; slot > GameSlot::Bot; )
            CheckTraceAreasForSlot(--slot, zone);
    }
}
// !FUNC 0x00419fd0 END

// !FUNC 0x0041b4a0 BEGIN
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
void CGaming::TickPlayerCollisions(CBulanek* actor) {
    InsertEntityByDepth(actor);
    if (actor->IsVisible()) {
        if (actor->IsLocalPlayer()) {
            for (uchar slot = GameSlot::Pickup + GameSlot::PickupCount; slot > GameSlot::Pickup; ) {
                --slot;
                if (actor->OverlapsEntity(CGaming_GetObjectAtSlotSafe(slot)))
                    actor->ApplyPickup(GameSlot::None, slot);
            }
        }
        if (game->PlayerCount() == 1) {
            if (actor->OverlapsEntity(bonuses[GameBonus::Invisibility]))
                OnPlayerCollectItem(actor, bonuses[GameBonus::Invisibility], GameBonus::Invisibility);
            if (actor->OverlapsEntity(bonuses[GameBonus::Time]))
                OnPlayerCollectItem(actor, bonuses[GameBonus::Time], GameBonus::Time);
            if (actor->OverlapsEntity(bonuses[GameBonus::Invulnerability]))
                OnPlayerCollectItem(actor, bonuses[GameBonus::Invulnerability], GameBonus::Invulnerability);
            if (actor->OverlapsEntity(bonuses[GameBonus::UnlimitedAmmo]))
                OnPlayerCollectItem(actor, bonuses[GameBonus::UnlimitedAmmo], GameBonus::UnlimitedAmmo);
        }
    }
    RetestTraceAreasForEntity(actor);
}
// !FUNC 0x0041f0c0 END

// !FUNC 0x00416830 BEGIN
void CGaming::SendScriptEvent(uchar slot, ushort message, uint first, uint second) {
    if (slot < GameSlot::Count && objects[slot])
        objects[slot]->SendEvent(CDSEventRecord::Notify, message, first, second);
}
// !FUNC 0x00416830 END

// !FUNC 0x00417e40 BEGIN
bool CGaming::IsPlayerSlotOccupied(uchar slot) {
    if (slot != GameSlot::None && slot < GameSlot::Count) {
        CGameView* entity = objects[slot];
        if (entity)
            return entity->GetObjectClassTable()->id == CBulanek::ClassId;
    }
    return false;
}
// !FUNC 0x00417e40 END

// !FUNC 0x00417e80 BEGIN
void CGaming::ResolvePlayerHit(uchar slot, uchar owner, uchar direction, CDSImage::Point* coords, bool notify) {
    if (notify && IsPlayerSlotOccupied(slot))
        game->SendPlayerHit(slot, owner, direction, coords);
    uint credit = 1;
    if (slot != GameSlot::None) {
        if (IsPlayerSlotOccupied(slot) && !notify)
            CGaming_GetObjectAtSlotUnchecked(slot)->SetPosition(coords->x, coords->y);
        SendScriptEvent(slot, GameEvent::Hit, (owner << 8) + direction, reinterpret_cast<uint>(&credit));
    }
    if (owner != GameSlot::None && credit)
        SendScriptEvent(owner, GameEvent::Kill, slot, 0);
}
// !FUNC 0x00417e80 END

// !FUNC 0x00417f80 BEGIN
uchar CGaming::GetWeaponKindAtSlot(uchar slot) {
    if (IsPlayerSlotOccupied(slot))
        return static_cast<CBulanek*>(CGaming_GetObjectAtSlotUnchecked(slot))->GetActiveWeaponKind();
    return 0;
}
// !FUNC 0x00417f80 END

// !FUNC 0x0041a0f0 BEGIN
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
bool CGaming::CDSView_OnKeyDown(uchar key, bool) {
    if (game->AppendKeyToInputBuffer(key, true))
        return true;
    if (key == VK_ESCAPE) {
        game->SetLocalMidGameStatus(1);
        return true;
    }
    return false;
}
// !FUNC 0x00416860 END

// !FUNC 0x004168a0 BEGIN
bool CGaming::CDSView_OnKeyUp(uchar key, bool) {
    return game->AppendKeyToInputBuffer(key, false);
}
// !FUNC 0x004168a0 END

// !FUNC 0x004168d0 BEGIN
CGameView* CGaming::CGaming_GetObjectAtSlotUnchecked(uchar slot) {
    return objects[slot];
}
// !FUNC 0x004168d0 END

// !FUNC 0x004168e0 BEGIN
bool CGaming::CGaming_IsRoundEndTransitionComplete() {
    if (pendingEndSounds)
        return false;
    return true;
}
// !FUNC 0x004168e0 END

// !FUNC 0x004168f0 BEGIN
void CGaming::PostRespawnForDeadPlayer() {
    for (int i = 0; i < GameSlot::PlayerCount; ++i) {
        CBulanek* player = static_cast<CBulanek*>(objects[GameSlot::Vampire + i]);
        if (player && player->death) {
            PostEvent(CDSEventRecord::Notify, GameEvent::Respawn, reinterpret_cast<uint>(player), 0);
            return;
        }
    }
}
// !FUNC 0x004168f0 END

// !FUNC 0x00416940 BEGIN
int CGaming::CGaming_CountActiveEntities() {
    int count = 0;
    CGameView** player = objects + GameSlot::Vampire;
    int remaining = GameSlot::PlayerCount;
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
int CGaming::CountScriptOpponents() {
    int count = 0;
    CGameView** opponent = objects + GameSlot::Opponent;
    int remaining = GameSlot::PlayerCount;
    do {
        if (*opponent)
            ++count;
        ++opponent;
    } while (--remaining);
    return count;
}
// !FUNC 0x00416970 END

// !FUNC 0x004169a0 BEGIN
void CGaming::PostTeamScoreHudEvent(uchar bonus, uchar player, uchar remote) {
    if (bonus < GameBonus::Time && scorePanel) {
        entityRoot->SendEvent(CDSEventRecord::Broadcast, GameEvent::StartBonus, (bonus << 8) + player, remote);
        scorePanel->SendEvent(CDSEventRecord::Broadcast, GameEvent::StartBonus, (bonus << 8) + player, remote);
    }
}
// !FUNC 0x004169a0 END

// !FUNC 0x00416a10 BEGIN
void CGaming::PostOpposingHudEvent(uchar bonus, uchar player, uchar remote) {
    if (scorePanel) {
        scorePanel->SendEvent(CDSEventRecord::Broadcast, GameEvent::EndBonus, (bonus << 8) + player, remote);
        entityRoot->SendEvent(CDSEventRecord::Broadcast, GameEvent::EndBonus, (bonus << 8) + player, remote);
    }
}
// !FUNC 0x00416a10 END

// !FUNC 0x00417f40 BEGIN
IDSImage* CGaming::LookupBulletFrameStrip(uchar direction, const BulletFrameSet* custom, uchar kind) {
    if (!custom)
        return bulletFrames[direction + kind * 4];
    return static_cast<IDSImage*>(custom->images[direction]->TryCast(IDSImage::InterfaceId));
}
// !FUNC 0x00417f40 END

// !FUNC 0x004180c0 BEGIN
void CGaming::OnRemoteReload(uchar slot) {
    static_cast<CBulanek*>(CGaming_GetObjectAtSlotUnchecked(slot))->CBulanek_ResetAmmoAndPlayReload();
}
// !FUNC 0x004180c0 END

// !FUNC 0x0041f010 BEGIN
void CGaming::OnRemotePickup(uchar slot, uchar kind, uchar itemSlot) {
    static_cast<CBulanek*>(CGaming_GetObjectAtSlotUnchecked(slot))->ApplyPickup(kind, itemSlot);
}
// !FUNC 0x0041f010 END

// !FUNC 0x0041f030 BEGIN
void CGaming::OnRemoteSpecialPickup(uchar slot) {
    static_cast<CBulanek*>(CGaming_GetObjectAtSlotUnchecked(slot))->ApplyPickup(CWeapon::Shotgun, GameSlot::Pickup);
}
// !FUNC 0x0041f030 END

// !FUNC 0x00420510 BEGIN
void CGaming::OnRemoteRespawn(uchar slot, uchar direction, const int* position) {
    static_cast<CBulanek*>(CGaming_GetObjectAtSlotUnchecked(slot))->Respawn(true, direction, position);
}
// !FUNC 0x00420510 END

// !FUNC 0x00420a70 BEGIN
void CGaming::OnRemotePrimaryAction(uchar slot) {
    static_cast<CBulanek*>(CGaming_GetObjectAtSlotUnchecked(slot))->TriggerPrimaryActionAndBroadcast();
}
// !FUNC 0x00420a70 END

// !FUNC 0x00419ca0 BEGIN
void CGaming::UnregisterAndRemoveObject(CGameView* entity) {
    if (entity && entity->parent) {
        if (entity == firstSortedEntity)
            firstSortedEntity = static_cast<CGameView*>(entity->nextSibling());
        if (entity == firstForegroundEntity)
            firstForegroundEntity = entity->nextSibling();
        RegisterObjectAtSlot(entity, GameSlot::None);
        entityRoot->DetachChild(entity);
        entity->gaming = 0;
    }
}
// !FUNC 0x00419ca0 END

// !FUNC 0x00419d60 BEGIN
void CGaming::ShowCountdown(ushort seconds) {
    if (seconds >= 1 && seconds <= 5)
        CDSAudioPlayer::PlayAndRelease(
            CDSAudioBank::TriggerBankSample(1, 0, 18, 0, 0, true), false);
    CDsString text;
    text.Assign(seconds);
    if (scorePanel)
        scorePanel->SetRoundTimerText(text);
    if (!game->FirstLocalPlayer()) {
        game->SendCountdown(seconds);
        if (!seconds)
            PostEvent(CDSEventRecord::Command, GameEvent::RoundComplete, 1, 0);
    }
}
// !FUNC 0x00419d60 END

// !FUNC 0x0041f210 BEGIN
void CGaming::EquipPlayerWeapon(uchar slot, uchar kind) {
    static_cast<CBulanek*>(CGaming_GetObjectAtSlotUnchecked(slot))->EquipWeapon(kind);
}
// !FUNC 0x0041f210 END

// !FUNC 0x004185a0 BEGIN
void CGaming::ReceiveCustomScriptPayload(IDSStream* stream) {
    int args[] = {reinterpret_cast<int>(stream)};
    script->CallExport(LevelEvent::NetworkMessage, 1, args);
}
// !FUNC 0x004185a0 END

// !FUNC 0x004209b0 BEGIN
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
void CGaming::ReceivePlayerState(uchar slot, uchar action, const CDSImage::Point& position) {
    CBulanek* actor = static_cast<CBulanek*>(CGaming_GetObjectAtSlotUnchecked(slot));
    if (action < PlayerState::Stop) {
        actor->SetPosition(position.x, position.y);
        actor->ApplyAction(action, true);
    } else if (action < PlayerState::Face) {
        actor->ApplyAction(action - PlayerState::Stop, false);
        actor->SetPosition(position.x, position.y);
    } else {
        actor->SetFacingTrack(action - PlayerState::Face, false);
        actor->SetPosition(position.x, position.y);
    }
}
// !FUNC 0x004209f0 END

// !FUNC 0x00419d20 BEGIN
void CGaming::ClearAllEntities() {
    while (CGameView* entity = static_cast<CGameView*>(entityRoot->GetFirstChild())) {
        UnregisterAndRemoveObject(entity);
        entity->ReleaseObject();
    }
}
// !FUNC 0x00419d20 END

// !FUNC 0x00419e40 BEGIN
void CGaming::RemovePickups() {
    UnregisterAndRemoveObject(bonuses[GameBonus::Invisibility]);
    UnregisterAndRemoveObject(bonuses[GameBonus::Invulnerability]);
    UnregisterAndRemoveObject(bonuses[GameBonus::UnlimitedAmmo]);
    UnregisterAndRemoveObject(bonuses[GameBonus::Time]);
    SetAmbientMode(WaitingForBonus);
}
// !FUNC 0x00419e40 END

// !FUNC 0x0041a270 BEGIN
void CGaming::ReleasePickup(CAnim*& pickup) {
    if (pickup) {
        UnregisterAndRemoveObject(pickup);
        pickup->ReleaseObject();
        pickup = 0;
    }
}
// !FUNC 0x0041a270 END

// !FUNC 0x0041a2a0 BEGIN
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
CGaming::CGaming() {}
// !FUNC 0x0041ab70 END

// !FUNC 0x0041aca0 BEGIN
ClassRegEntry* CGaming::GetObjectClassTable() {
    return &gamingClass;
}
// !FUNC 0x0041aca0 END

// !FUNC 0x0041acb0 BEGIN
// !FUNC 0x0041acb0 END

// !FUNC 0x0041acc0 BEGIN
// !FUNC 0x0041acc0 END

// !FUNC 0x0041acd0 BEGIN
// !FUNC 0x0041acd0 END

// !FUNC 0x0041ace0 BEGIN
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
    case GameBonus::Invisibility:
        RegisterEntity(bonuses[GameBonus::Invisibility]);
        break;
    case GameBonus::Invulnerability:
        RegisterEntity(bonuses[GameBonus::Invulnerability]);
        break;
    case GameBonus::UnlimitedAmmo:
        RegisterEntity(bonuses[GameBonus::UnlimitedAmmo]);
        break;
    case GameBonus::Time:
        RegisterEntity(bonuses[GameBonus::Time]);
        break;
    }
    SetAmbientMode(BonusVisible);
}
// !FUNC 0x0041b500 END

// !FUNC 0x0041b5a0 BEGIN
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
    if (game->PlayerCount() == 1 && !Scheduler_GetEventSlot(BonusTimer)->IsSuspended())
        PauseEntry::Append(entries, PauseEntry::Timer, Scheduler_GetEventSlot(BonusTimer));
    if (!game->FirstLocalPlayer() && weaponCount > BasicWeaponCount)
        PauseEntry::Append(entries, PauseEntry::Timer, Scheduler_GetEventSlot(WeaponTimer));
    if (!game->FirstLocalPlayer() && Scheduler_GetEventSlot(VampireTimer) &&
        !Scheduler_GetEventSlot(VampireTimer)->IsSuspended())
        PauseEntry::Append(entries, PauseEntry::Timer, Scheduler_GetEventSlot(VampireTimer));
}
// !FUNC 0x0041b620 END

// !FUNC 0x0041b850 BEGIN
CGaming::~CGaming() {
    if (script)
        script->CallExport(LevelEvent::Shutdown, 0, 0);
    ReleasePickup(bonuses[GameBonus::Time]);
    ReleasePickup(bonuses[GameBonus::UnlimitedAmmo]);
    ReleasePickup(bonuses[GameBonus::Invulnerability]);
    ReleasePickup(bonuses[GameBonus::Invisibility]);
    ClearAllEntities();
    FreeDangerZones();
    CDSAudioPlayer::StopAll();
    effectsBank.Reset(0);
}
// !FUNC 0x0041b850 END

// !FUNC 0x0041bee0 BEGIN
// !FUNC 0x0041bee0 END

// !FUNC 0x0041c140 BEGIN
void CGaming::OnShow(uchar shown) {
    CDSView::OnShow(shown);
    if (shown) {
        script->CallExport(LevelEvent::Start, 0, 0);
        if (musicPlayer)
            musicPlayer->CDSAudioPlayer_Play(1);
        if (!game->FirstLocalPlayer() && game->round.gameType == CBulanciConfigStore::TimeLimit)
            game->StartCountdown();

        uchar count = game->PlayerCount();
        while (count)
            RetestTraceAreasForEntity(static_cast<CBulanek*>(CGaming_GetObjectAtSlotUnchecked(--count)));
        if (CGaming_GetObjectAtSlotSafe(GameSlot::Count - 1)) {
            for (uchar remaining = GameSlot::BotCount; remaining; --remaining)
                RetestTraceAreasForEntity(static_cast<CBulanek*>(CGaming_GetObjectAtSlotUnchecked(GameSlot::Count - remaining)));
        }

        if (!game->FirstLocalPlayer() && weaponCount > BasicWeaponCount) {
            uint delay = 5000;
            if (game->PlayerCount() == 1)
                delay = 10000;
            Scheduler_RegisterEventSlot(WeaponTimer, delay, EventSlot::TrackTime | EventSlot::Repeat);
        }
        CGame* current = game;
        if (!current->FirstLocalPlayer() && current->FindResourceByName(current->level)->key == VampireLevel)
            Scheduler_RegisterEventSlot(VampireTimer, 7000, EventSlot::TrackTime | EventSlot::Repeat);
    } else if (musicPlayer) {
        musicPlayer->CDSAudioPlayer_Stop(1);
    }
}
// !FUNC 0x0041c140 END

// !FUNC 0x0041c290 BEGIN
void CGaming::RunPreMatchModal() {
    game->BeginMessageBuffering();
    uchar saved[256];
    memcpy(saved, dsApp->keyState, sizeof(saved));
    saved[VK_ESCAPE] = 1;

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

    uint pausedAt = elapsedMilliseconds;
    static_cast<CBulanci*>(dsApp)->cursor = 1;
    RefreshInputChainCursor();
    pauseAudio->CDSAudioPlayer_Play(1);
    pauseDialog->CDSView_DoModal(0);
    pauseAudio->CDSAudioPlayer_Stop(1);
    static_cast<CBulanci*>(dsApp)->cursor = 0;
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
        dsAllocator.Free(entry);
    }

    dsApp->SyncKeyLatchAfterModal(saved);
    game->DrainRecordedNetMessages();
}
// !FUNC 0x0041c290 END

// !FUNC 0x0041d5f0 BEGIN
void CGaming::CDSApp_RouteSyntheticCloseEvent(ushort message, uint first, uint second) {
    if (message & CDSEventRecord::CloseMask) {
        if (pendingCloseCommand == NoCloseCommand) {
            pendingCloseCommand = message;
            game->EndRound(message == CDSEventRecord::Quit || first != 0, message);
            ++pendingEndSounds;
            CDSAudioPlayer::PlayAndRelease(
                CDSAudioBank::TriggerBankSample(1, 0, 17, 0, this, true), false);
            while (!CGaming_IsRoundEndTransitionComplete())
                dsApp->PumpTick();
            EndModal(pendingCloseCommand);
        } else if (message == CDSEventRecord::Quit) {
            pendingCloseCommand = message;
        }
    } else if (message == GameEvent::ShowPauseDialog && pendingCloseCommand == NoCloseCommand) {
        RunPreMatchModal();
    } else {
        CDSView::CDSApp_RouteSyntheticCloseEvent(message, first, second);
    }
}
// !FUNC 0x0041d5f0 END

// !FUNC 0x0041f050 BEGIN
void CGaming::OnTimer(uint index) {
    if (index == BonusTimer) {
        switch (bonusState) {
        case WaitingForBonus:
            ShowRandomPickup();
            break;
        case BonusVisible:
            RemovePickups();
            break;
        }
    } else if (index == WeaponTimer) {
        if (rand() * 101 / 32768 < 80)
            SpawnRandomPickup();
    } else if (index == VampireTimer) {
        PostRespawnForDeadPlayer();
    }
}
// !FUNC 0x0041f050 END

// !FUNC 0x00420480 BEGIN
void CGaming::RespawnPlayer(CBulanek* actor) {
    static bool respawningExtraPlayer;
    actor->Respawn(false, rand() * 4 / 32768, 0);
    RetestTraceAreasForEntity(actor);
    if (!respawningExtraPlayer && actor->slot >= GameSlot::Vampire && actor->slot < GameSlot::Opponent &&
        rand() * 3 / 32768 == 0) {
        respawningExtraPlayer = true;
        int count = CGaming_CountActiveEntities();
        if (count < GameSlot::PlayerCount)
            RespawnPlayer(static_cast<CBulanek*>(objects[GameSlot::Vampire + count]));
        respawningExtraPlayer = false;
    }
}
// !FUNC 0x00420480 END

// !FUNC 0x004206a0 BEGIN
void CGaming::OnEvent(ushort message, uint first, uint second) {
    switch (message) {
    case GameEvent::SoundEnded:
        --pendingEndSounds;
        break;
    case GameEvent::Chat:
        pauseDialog->SendEvent(CDSEventRecord::Broadcast, GameEvent::Chat, first, second);
        break;
    case GameEvent::PauseState:
        if (pendingCloseCommand == NoCloseCommand) {
            pauseDialog->SendEvent(CDSEventRecord::Notify, GameEvent::PauseState, first, second);
            if (scorePanel)
                scorePanel->SendEvent(CDSEventRecord::Notify, GameEvent::PauseState, first, second);
        }
        break;
    case GameEvent::RemoveExpiredShots:
        RemoveExpiredShots();
        break;
    case GameEvent::RemoveTeleportPoints:
        RemoveTeleportPoints(reinterpret_cast<CBulanek*>(first));
        break;
    case GameEvent::Respawn:
        RespawnPlayer(reinterpret_cast<CBulanek*>(first));
        break;
    case CDSEventRecord::AppDeactivated:
        game->SetLocalMidGameStatus(1);
        break;
    default:
        CDSView::OnEvent(message, first, second);
    }
}
// !FUNC 0x004206a0 END

// !FUNC 0x004180e0 BEGIN
void CGaming::UpdateScoreHud(CBulanek* actor) {
    uchar slot = actor->GetSlot();
    int score = actor->score;
    game->CopyScoreBlockToSlot(slot, score, actor->scoreBySlot);
    uint limit;
    uchar mode = game->GetModeAndScoreLimit(limit);
    if (mode != CBulanciConfigStore::DeathLimit && scorePanel)
        scorePanel->UpdatePlayerScore(slot, true);
    if (mode != CBulanciConfigStore::ScoreLimit)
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
            PostEvent(CDSEventRecord::Command, GameEvent::RoundComplete, 1, 0);
    }
}
// !FUNC 0x004180e0 END

// !FUNC 0x004183d0 BEGIN
int CGaming::CExplosion_CollectEntitiesInBlastRect(const RECT* area, CGameView** hits, char excludeFireThrough) {
    CDSRect collision(0, 0, 0, 0);
    int count = 0;
    CGameView* view = static_cast<CGameView*>(entityRoot->children.GetFirst());
    while (view) {
        if (view->active) {
            view->GetWorldCollisionRect(&collision);
            CDSRect clipped(area->left, area->top, area->right, area->bottom);
            if (!clipped.Intersect(collision).IsEmpty()) {
                if (!excludeFireThrough)
                    hits[count++] = view;
                else if (!view->fireThrough)
                    hits[count++] = view;
            }
        }
        view = static_cast<CGameView*>(view->nextSibling());
    }
    return count;
}
// !FUNC 0x004183d0 END

// !FUNC 0x004184a0 BEGIN
void CGaming::InsertEntityByDepth(CGameView* entity) {
    int depth = entity->GetSpatialBucketKey();
    CGameView* anchor = 0;
    CGameView* current = entity;
    while (current != firstSortedEntity) {
        current = static_cast<CGameView*>(current->previousSibling());
        if (current->GetSpatialBucketKey() <= depth)
            break;
        anchor = current;
    }
    if (anchor) {
        if (anchor == firstSortedEntity)
            firstSortedEntity = entity;
        entity->MoveBefore(anchor);
        return;
    }
    current = static_cast<CGameView*>(entity->nextSibling());
    while (current != firstForegroundEntity && current->GetSpatialBucketKey() < depth) {
        anchor = current;
        current = static_cast<CGameView*>(current->nextSibling());
    }
    if (anchor) {
        if (entity == firstSortedEntity)
            firstSortedEntity = static_cast<CGameView*>(entity->nextSibling());
        entity->MoveAfter(anchor);
    }
}
// !FUNC 0x004184a0 END

// !FUNC 0x0041a020 BEGIN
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
    SetAmbientMode(WaitingForBonus);
}
// !FUNC 0x0041a020 END

// !FUNC 0x0041a140 BEGIN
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
void CGaming::RegisterEntity(CGameView* entity) {
    CGaming_AddEntity(entity, GameLayer::ByDepth);
    PlaceAtSafeLocation(entity);
}
// !FUNC 0x0041b390 END

// !FUNC 0x0041cfb0 BEGIN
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
    CGaming_AddEntity(source, GameLayer::ByDepth);
    CTeleportPoint* destination = new CTeleportPoint(actor, this, false);
    teleportPoints.Insert(destination, 0, true);
    CGaming_AddEntity(destination, GameLayer::Current);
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
int CGaming::CExplosion_CollectLandminesInBlastRect(const RECT* area, CGameView** hits) {
    int count = 0;
    CGameView* view = static_cast<CGameView*>(entityRoot->children.GetFirst());
    while (view) {
        if (view->GetObjectClassTable()->id == CMina::ClassId) {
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
void CGaming::CGaming_AddEntity(CGameView* entity, uchar layer) {
    if (layer != GameLayer::Current)
        CGaming_SetEntityRegisterMode(layer);
    entity->gaming = this;
    switch (registerMode) {
    case GameLayer::Foreground:
        entityRoot->CDSView_AddChild(entity, 0);
        if (!firstForegroundEntity)
            firstForegroundEntity = entity;
        if (!firstSortedEntity)
            firstSortedEntity = entity;
        break;
    case GameLayer::ByDepth:
        entityRoot->CDSView_AddChild(entity, firstForegroundEntity);
        if (!firstSortedEntity || !firstSortedEntity->depthSorted)
            firstSortedEntity = entity;
        InsertEntityByDepth(entity);
        break;
    case GameLayer::Background:
        entityRoot->CDSView_AddChild(entity, firstSortedEntity);
        break;
    }
}
// !FUNC 0x0041a390 END

// !FUNC 0x0041b420 BEGIN
DangerZoneNode* CGaming::AppendDangerZoneNode(uint id, const CDSRect* area, uint flags, CGameView* owner) {
    DangerZoneNode* zone = new DangerZoneNode;
    zone->bounds = *area;
    zone->state = 0;
    zone->id = id;
    zone->flags = flags;
    zone->owner = owner;
    if (owner)
        owner->EnableEvents(CDSEventRecord::Notify);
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
        dsApp->CDSView_AddChild(&loading, 0);
        attached = true;
        dsApp->FrameBody();
        CDSObject* object = App()->GetGame()->GetResource(musicId);
        CDSStreamReference<IDSAudioSource> source(object, audioSourceInterface);
        bool opened = false;
        void* handle;
        try {
            CDSStreamRef file(path.OpenFile(10));
            file->WriteBytes(&source->format, sizeof(source->format));
            uint remaining = source->format.byteLength;
            handle = source->Open();
            opened = true;
            uchar buffer[0x4000];
            while (remaining) {
                uint size = remaining < sizeof(buffer) ? remaining : sizeof(buffer);
                source->Read(&handle, buffer, size);
                file->WriteBytes(buffer, size);
                remaining -= size;
                loading.SetProgress(source->format.byteLength - remaining, source->format.byteLength);
                dsApp->PollEventsAndRunFrame();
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
        dsApp->DetachChild(&loading);
        LoadBackgroundMusic(path);
    } catch (CDSException* error) {
        if (attached)
            dsApp->DetachChild(&loading);
        CMsgDialog::ShowModal(error->CDSException_GetMessageW());
        error->ReleaseObject();
    }
}
// !FUNC 0x0041d2e0 END

// !FUNC 0x0041ba60 BEGIN
void CGaming::SetMusicAndSoundBank(uint music, uint bank) {
    musicId = music;
    if (bank != 0) {
        soundBank.Reset(reinterpret_cast<CDSAudioBank*>(static_cast<CBulanci*>(dsApp)->game.GetResource(bank)));
    }
}
// !FUNC 0x0041ba60 END

// !FUNC 0x0041ff90 BEGIN
CGaming::CGaming(CGame* owner) {
    bounds.SetOrigin(0, 0);
    bounds.SetCorner(800, 600);
    memset(objects, 0, sizeof(objects));
    game = owner;
    unknown30C = 0;
    musicEnabled = true;
    firstForegroundEntity = 0;
    firstSortedEntity = 0;
    pendingCloseCommand = NoCloseCommand;
    EnableEvents(CDSEventRecord::AllEvents);
    options |= Focusable;
    srand(game->RandomSeed());
    weaponCount = BasicWeaponCount;
    if (owner->config.supportsWeaponMode && owner->round.weaponMode == CBulanciConfigStore::AllWeapons)
        weaponCount = CWeapon::KindCount;
    IDSStorage* resources = dsApp->resources;
    pendingEndSounds = 0;
    pauseAudio.Reset(CBulanci::CreateAudioPlayerFromResource(2, PauseMusic, 0, 0, false));
    effectsBank.Reset(reinterpret_cast<CDSAudioBank*>(resources->GetResource(EffectsBank, 0)));
    for (int i = 0; i < 16; ++i) {
        CDSObject* resource = resources->GetResource(bulletFrameKeys[i], 0);
        CDSImage::RasterRef& frame = bulletFrames[i];
        if (frame.image)
            frame.image->Release();
        if (resource)
            frame.image = static_cast<IDSImage*>(resource->CheckedCast(imageInterfaceType.id));
    }
    musicId = 0;
    bonuses[GameBonus::Invisibility] = 0;
    bonuses[GameBonus::Invulnerability] = 0;
    bonuses[GameBonus::UnlimitedAmmo] = 0;
    bonuses[GameBonus::Time] = 0;
    bonusState = WaitingForBonus;
    entityRoot = new CDSView(CDSRect(0, 0, 800, 515));
    entityRoot->EnableEvents(CDSEventRecord::Broadcast);
    scorePanel = 0;
    CGame* current = game;
    uint levelKey = current->FindResourceByName(current->level)->key;
    CBulanci* app = static_cast<CBulanci*>(dsApp);
    script.Reset(reinterpret_cast<CLevelScript*>(app->GetGame()->GetResource(levelKey)));
    script->Detach();
    script->Bind(this, game);
    script->CallExport(LevelEvent::Initialize, 0, 0);
    try {
        if (weaponCount == BasicWeaponCount)
            SpawnSpecialPickupIfAllowed(true);
        if (game->PlayerCount() == 1) {
            CreateAnimation(&bonuses[GameBonus::Invisibility], InvisibilityBonus, false);
            CreateAnimation(&bonuses[GameBonus::Invulnerability], ShieldBonus, false);
            CreateAnimation(&bonuses[GameBonus::UnlimitedAmmo], AmmoBonus, false);
            CreateAnimation(&bonuses[GameBonus::Time], TimeBonus, false);
            Scheduler_RegisterEventSlot(BonusTimer, 0, EventSlot::TrackTime | EventSlot::Repeat);
            SetAmbientMode(WaitingForBonus);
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
void* CGaming::CreateObject() {
    return new CGaming;
}
// !FUNC 0x0041be70 END

// !FUNC 0x0041f1d0 BEGIN
void CGaming::SpawnSpecialPickupIfAllowed(bool force) {
    if (!force && game->FirstLocalPlayer())
        return;
    if (weaponCount == BasicWeaponCount && game->PlayerCount() == 1)
        return;
    SpawnPickupAndBroadcast(1);
}
// !FUNC 0x0041f1d0 END

// !FUNC 0x0047bc00 BEGIN
ClassRegEntry gamingClass(CGaming::ClassId, &viewClass, CGaming::CreateObject);
// !FUNC 0x0047bc00 END

// !FUNC 0x0047e240 BEGIN
// !FUNC 0x0047e240 END

// !FUNC 0x0047bc30 BEGIN
CDSInterfaceLink gamingUpdatedLink(&gamingClass, &updatedInterface,
    CastClassInterface<CGaming, IDSUpdated>);
// !FUNC 0x0047bc30 END

// !FUNC 0x0047e250 BEGIN
// !FUNC 0x0047e250 END

