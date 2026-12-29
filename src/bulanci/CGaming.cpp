#include "CGaming.h"
#include "CDSCollection.h"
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
#include "CDSFlxFile.h"
#include "CTeleportPoint.h"
#include "CDSWavStream.h"
#include "CDSFileStream.h"
#include "CDSException.h"
#include "CLoadingLevel.h"
#include "CMsgDialog.h"

static inline CBulanci* App() { return static_cast<CBulanci*>(dsApp); }

inline CBulanek* CGaming::PlayerAt(uchar slot) {
    return static_cast<CBulanek*>(CGaming_GetObjectAtSlotUnchecked(slot));
}

const int bulletFrameKeys[] = {
    0x1006e, 0x1006f, 0x10070, 0x1006d,
    0x10018, 0x10019, 0x1001a, 0x10017,
    0x10032, 0x10033, 0x10034, 0x10031,
    0x10050, 0x10051, 0x10052, 0x1004f
};

void CGaming::TriggerLevelScriptSound(uchar slot, int sound) {
    CGameView* entity = CGaming_GetObjectAtSlotSafe(slot);
    if (entity) {
        CDSRect area(0, 0, 0, 0);
        if (entity->GetObjectClassTable()->id == CObstacle::ClassId)
            entity->GetWorldCollisionRect(&area);
        else
            area = entity->bounds;
        CDSAudioPlayer::PlayAndRelease(
            CDSAudioBank::TriggerBankSample(CDSAudioPlayer::EffectsChannel, soundBank, sound, _Globals::ComputeSpatialPan(&area), 0, true), false);
    } else {
        CDSAudioPlayer::PlayAndRelease(
            CDSAudioBank::TriggerBankSample(CDSAudioPlayer::EffectsChannel, soundBank, sound, 0, 0, true), false);
    }
}

void CGaming::SpawnBulletAndPlaySound(const ShotOrigin& origin, uchar direction, uchar slot, uchar flags,
                                     const RECT* area, const CDSCollection* frames) {
    PostEvent(CDSEventRecord::Notify, GameEvent::RemoveExpiredShots, 0, 0);
    uchar kind = flags & ShotMask;
    if (kind) {
        CShot* shot = new CShot(origin, this, direction, slot, kind - 1, frames);
        shots.Insert(shot, 0, true);
        CGaming_AddEntity(shot, GameLayer::ByDepth);
    }
    int sound;
    switch (flags & SoundMask) {
    case PistolSound: sound = CWeapon::PistolFire; break;
    case ShotgunSound: sound = CWeapon::ShotgunFire; break;
    case EmptySound: sound = CWeapon::PistolEmpty; break;
    default: return;
    }
    CDSAudioPlayer::PlayAndRelease(
        CDSAudioBank::TriggerBankSample(CDSAudioPlayer::EffectsChannel, 0, sound, _Globals::ComputeSpatialPan(area), 0, true), false);
}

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
        int deaths = PlayerAt(i)->deathCount;
        if (deaths < fewestDeaths) {
            leader = PlayerAt(i);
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

void CGaming::SpawnPlayer(uchar slot, int color, int hits, int speed, int weapon) {
    CBulanek* actor = new CBulanek(game, slot, this, 0, color, hits, speed, weapon);
    CGaming_AddEntity(actor, GameLayer::Current);
    RegisterObjectAtSlot(actor, slot);
    PlaceAtSafeLocation(actor);
    actor->SetFacingTrack(rand() * GameDirection::Count / (RAND_MAX + 1), false);
}

void CGaming::SpawnPlayerAtSlot(uchar slot) {
    SpawnPlayer(slot, -1, 1, 100, 0);
}

void CGaming::SendZoneEvent(DangerZoneNode* zone, bool entered) {
    if (zone->owner)
        zone->owner->SendEvent(CDSEventRecord::Notify, entered ? GameEvent::EnterZone : GameEvent::LeaveZone, reinterpret_cast<uint>(zone), 0);
}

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

void CGaming::FreeDangerZones() {
    for (int count = dangerZones.size; count; )
        delete static_cast<DangerZoneNode*>(dangerZones.entries[--count]);
    dangerZones.Clear();
}

void CGaming::DispatchZoneTransition(uint slot, DangerZoneNode* zone, bool entered) {
    uint actor = slot;
    if (slot > GameSlot::LastPlayer)
        actor = DangerZoneNode::OpponentBitBase - slot;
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

void CGaming::UpdateZoneState(uint slot, bool inside, DangerZoneNode* zone, bool invisible) {
    if (slot > GameSlot::LastPlayer) {
        if (!(zone->flags & DangerZoneNode::IncludeOpponents))
            return;
        slot = DangerZoneNode::OpponentBitBase - slot;
    }
    if (inside && (!invisible || (zone->flags & DangerZoneNode::IncludeInvisible))) {
        if (!(zone->state & (1u << slot)))
            DispatchZoneTransition(slot, zone, true);
    } else if (zone->state & (1u << slot)) {
        DispatchZoneTransition(slot, zone, false);
    }
}

void CGaming::FireBitmapEvent(CGameView* view, ushort eventId) {
    int args[] = {view->slot, eventId};
    script->CallExport(LevelEvent::Bitmap, 2, args);
}

int CGaming::FireSlotPlacedEvent(uchar slot, uchar owner, uchar direction) {
    int args[] = {slot, owner, direction & 3};
    return script->CallExport(LevelEvent::Hit, 3, args);
}

void CGaming::FireSlotDisplacedEvent(uchar slot, uchar victim) {
    int args[] = {slot, victim};
    script->CallExport(LevelEvent::Kill, 2, args);
}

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

void CGaming::CheckTraceAreasForSlot(uint slot, DangerZoneNode* zone) {
    CBulanek* actor = static_cast<CBulanek*>(objects[slot]);
    if (actor) {
        CDSRect area(0, 0, 0, 0);
        actor->GetWorldCollisionRect(&area);
        CheckTraceAreasForEntity(zone, slot, &area, actor->invisible);
    }
}

void CGaming::UpdateTraceAreas(DangerZoneNode* zone) {
    if (next) {
        for (uint slot = game->PlayerCount(); slot; )
            CheckTraceAreasForSlot(--slot, zone);
        for (uint slot = GameSlot::Count; slot > GameSlot::Bot; )
            CheckTraceAreasForSlot(--slot, zone);
    }
}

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

void CGaming::SendScriptEvent(uchar slot, ushort message, uint first, uint second) {
    if (slot < GameSlot::Count && objects[slot])
        objects[slot]->SendEvent(CDSEventRecord::Notify, message, first, second);
}

bool CGaming::IsPlayerSlotOccupied(uchar slot) {
    if (slot != GameSlot::None && slot < GameSlot::Count) {
        CGameView* entity = objects[slot];
        if (entity)
            return entity->GetObjectClassTable()->id == CBulanek::ClassId;
    }
    return false;
}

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

uchar CGaming::GetWeaponKindAtSlot(uchar slot) {
    if (IsPlayerSlotOccupied(slot))
        return PlayerAt(slot)->GetActiveWeaponKind();
    return 0;
}

bool CGaming::TryGetPlayerCoords(uchar slot, CDSImage::Point* coords) {
    if (IsPlayerSlotOccupied(slot)) {
        if (!PlayerAt(slot)->IsLocalPlayer())
            return false;
        const RECT& rect = CGaming_GetObjectAtSlotUnchecked(slot)->bounds;
        coords->x = rect.left;
        coords->y = rect.top;
    }
    return true;
}

bool CGaming::CDSView_OnKeyDown(uchar key, bool) {
    if (game->AppendKeyToInputBuffer(key, true))
        return true;
    if (key == VK_ESCAPE) {
        game->SetLocalMidGameStatus(1);
        return true;
    }
    return false;
}

bool CGaming::CDSView_OnKeyUp(uchar key, bool) {
    return game->AppendKeyToInputBuffer(key, false);
}

CGameView* CGaming::CGaming_GetObjectAtSlotUnchecked(uchar slot) {
    return objects[slot];
}

bool CGaming::CGaming_IsRoundEndTransitionComplete() {
    if (pendingEndSounds)
        return false;
    return true;
}

void CGaming::PostRespawnForDeadPlayer() {
    for (int i = 0; i < GameSlot::PlayerCount; ++i) {
        CBulanek* player = static_cast<CBulanek*>(objects[GameSlot::Vampire + i]);
        if (player && player->death) {
            PostEvent(CDSEventRecord::Notify, GameEvent::Respawn, reinterpret_cast<uint>(player), 0);
            return;
        }
    }
}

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

void CGaming::PostTeamScoreHudEvent(uchar bonus, uchar player, uchar remote) {
    if (bonus < GameBonus::Time && scorePanel) {
        entityRoot->SendEvent(CDSEventRecord::Broadcast, GameEvent::StartBonus, (bonus << 8) + player, remote);
        scorePanel->SendEvent(CDSEventRecord::Broadcast, GameEvent::StartBonus, (bonus << 8) + player, remote);
    }
}

void CGaming::PostOpposingHudEvent(uchar bonus, uchar player, uchar remote) {
    if (scorePanel) {
        scorePanel->SendEvent(CDSEventRecord::Broadcast, GameEvent::EndBonus, (bonus << 8) + player, remote);
        entityRoot->SendEvent(CDSEventRecord::Broadcast, GameEvent::EndBonus, (bonus << 8) + player, remote);
    }
}

IDSImage* CGaming::LookupBulletFrameStrip(uchar direction, const CDSCollection* frames, uchar kind) {
    if (!frames)
        return bulletFrames[direction + kind * GameDirection::Count];
    return static_cast<CDSObject*>((*frames)[direction])->TryCast<IDSImage>();
}

void CGaming::OnRemoteReload(uchar slot) {
    PlayerAt(slot)->CBulanek_ResetAmmoAndPlayReload();
}

void CGaming::OnRemotePickup(uchar slot, uchar kind, uchar itemSlot) {
    PlayerAt(slot)->ApplyPickup(kind, itemSlot);
}

void CGaming::OnRemoteSpecialPickup(uchar slot) {
    PlayerAt(slot)->ApplyPickup(CWeapon::Shotgun, GameSlot::Pickup);
}

void CGaming::OnRemoteRespawn(uchar slot, uchar direction, const int* position) {
    PlayerAt(slot)->Respawn(true, direction, position);
}

void CGaming::OnRemotePrimaryAction(uchar slot) {
    PlayerAt(slot)->TriggerPrimaryActionAndBroadcast();
}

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

void CGaming::ShowCountdown(ushort seconds) {
    if (seconds >= 1 && seconds <= 5)
        CDSAudioPlayer::PlayAndRelease(
            CDSAudioBank::TriggerBankSample(CDSAudioPlayer::EffectsChannel, 0, CDSAudioBank::CountdownSample, 0, 0, true), false);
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

void CGaming::EquipPlayerWeapon(uchar slot, uchar kind) {
    PlayerAt(slot)->EquipWeapon(kind);
}

void CGaming::ReceiveCustomScriptPayload(IDSStream* stream) {
    int args[] = {reinterpret_cast<int>(stream)};
    script->CallExport(LevelEvent::NetworkMessage, 1, args);
}

bool CGaming::DispatchPlayerAction(uchar slot, uchar action, bool pressed) {
    CBulanek* actor = PlayerAt(slot);
    if (actor->CanDispatchPlayerAction(action, pressed)) {
        actor->ApplyAction(action, pressed);
        return true;
    }
    return false;
}

void CGaming::ReceivePlayerState(uchar slot, uchar action, const CDSImage::Point& position) {
    CBulanek* actor = PlayerAt(slot);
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

void CGaming::ClearAllEntities() {
    while (CGameView* entity = static_cast<CGameView*>(entityRoot->GetFirstChild())) {
        UnregisterAndRemoveObject(entity);
        entity->ReleaseObject();
    }
}

void CGaming::RemovePickups() {
    UnregisterAndRemoveObject(bonuses[GameBonus::Invisibility]);
    UnregisterAndRemoveObject(bonuses[GameBonus::Invulnerability]);
    UnregisterAndRemoveObject(bonuses[GameBonus::UnlimitedAmmo]);
    UnregisterAndRemoveObject(bonuses[GameBonus::Time]);
    SetAmbientMode(WaitingForBonus);
}

void CGaming::ReleasePickup(CAnim*& pickup) {
    if (pickup) {
        UnregisterAndRemoveObject(pickup);
        pickup->ReleaseObject();
        pickup = 0;
    }
}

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

CGaming::CGaming() {}

ClassRegEntry* CGaming::GetObjectClassTable() {
    return &gamingClass;
}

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

void CGaming::ShowRandomPickup() {
    int roll = rand() * 256 / (RAND_MAX + 1);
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

void CGaming::CollectPauseTimers(CDynPtrArray* entries) {
    if (game->PlayerCount() == 1 && !Scheduler_GetEventSlot(BonusTimer)->IsSuspended())
        PauseEntry::Append(entries, PauseEntry::Timer, Scheduler_GetEventSlot(BonusTimer));
    if (!game->FirstLocalPlayer() && weaponCount > BasicWeaponCount)
        PauseEntry::Append(entries, PauseEntry::Timer, Scheduler_GetEventSlot(WeaponTimer));
    if (!game->FirstLocalPlayer() && Scheduler_GetEventSlot(VampireTimer) &&
        !Scheduler_GetEventSlot(VampireTimer)->IsSuspended())
        PauseEntry::Append(entries, PauseEntry::Timer, Scheduler_GetEventSlot(VampireTimer));
}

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
    effectsBank.Clear();
}

void CGaming::OnShow(uchar shown) {
    CDSView::OnShow(shown);
    if (shown) {
        script->CallExport(LevelEvent::Start, 0, 0);
        if (musicPlayer)
            musicPlayer->CDSAudioPlayer_Play(true);
        if (!game->FirstLocalPlayer() && game->round.gameType == CBulanciConfigStore::TimeLimit)
            game->StartCountdown();

        uchar count = game->PlayerCount();
        while (count)
            RetestTraceAreasForEntity(PlayerAt(--count));
        if (CGaming_GetObjectAtSlotSafe(GameSlot::Count - 1)) {
            for (uchar remaining = GameSlot::BotCount; remaining; --remaining)
                RetestTraceAreasForEntity(PlayerAt(GameSlot::Count - remaining));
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
        musicPlayer->CDSAudioPlayer_Stop(true);
    }
}

void CGaming::RunPreMatchModal() {
    game->BeginMessageBuffering();
    uchar saved[CDSApp::KeyCount];
    memcpy(saved, dsApp->keyState, sizeof(saved));
    saved[VK_ESCAPE] = CDSApp::KeyDown;

    CDynPtrArray entries;
    CollectPauseTimers(&entries);
    CGameView* view = static_cast<CGameView*>(entityRoot->GetFirstChild());
    while (view) {
        view->QueuePlayback(&entries);
        view = static_cast<CGameView*>(view->nextSibling());
    }
    game->CollectPauseTimers(&entries);
    script->QueueActiveTimers(&entries);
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
            player->CDSAudioPlayer_Stop(false);
            break;
        }
        }
    }

    uint pausedAt = elapsedMilliseconds;
    App()->cursor = CBulanci::GunCursor;
    RefreshInputChainCursor();
    pauseAudio->CDSAudioPlayer_Play(true);
    pauseDialog->CDSView_DoModal(0);
    pauseAudio->CDSAudioPlayer_Stop(true);
    App()->cursor = CBulanci::HiddenCursor;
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

void CGaming::CDSApp_RouteSyntheticCloseEvent(ushort message, uint first, uint second) {
    if (message & CDSEventRecord::CloseMask) {
        if (pendingCloseCommand == NoCloseCommand) {
            pendingCloseCommand = message;
            game->EndRound(message == CDSEventRecord::Quit || first != 0, message);
            ++pendingEndSounds;
            CDSAudioPlayer::PlayAndRelease(
                CDSAudioBank::TriggerBankSample(CDSAudioPlayer::EffectsChannel, 0, CDSAudioBank::StartStopSample, 0, this, true), false);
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
        if (rand() * 101 / (RAND_MAX + 1) < 80)
            SpawnRandomPickup();
    } else if (index == VampireTimer) {
        PostRespawnForDeadPlayer();
    }
}

void CGaming::RespawnPlayer(CBulanek* actor) {
    static bool respawningExtraPlayer;
    actor->Respawn(false, rand() * GameDirection::Count / (RAND_MAX + 1), 0);
    RetestTraceAreasForEntity(actor);
    if (!respawningExtraPlayer && actor->slot >= GameSlot::Vampire && actor->slot < GameSlot::Opponent &&
        rand() * 3 / (RAND_MAX + 1) == 0) {
        respawningExtraPlayer = true;
        int count = CGaming_CountActiveEntities();
        if (count < GameSlot::PlayerCount)
            RespawnPlayer(static_cast<CBulanek*>(objects[GameSlot::Vampire + count]));
        respawningExtraPlayer = false;
    }
}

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
        if (PlayerAt(i)->score > best) {
            leader = PlayerAt(i);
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

int CGaming::CExplosion_CollectEntitiesInBlastRect(const RECT* area, CGameView** hits, char excludeFireThrough) {
    CDSRect collision(0, 0, 0, 0);
    int count = 0;
    CGameView* view = static_cast<CGameView*>(entityRoot->GetFirstChild());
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

void CGaming::OnPlayerCollectItem(CBulanek* actor, CGameView* item, uint kind) {
    UnregisterAndRemoveObject(item);
    actor->SendTeamScoreOnCollect(kind);
    int sound = OpponentBonusSound;
    if (!actor->slot) {
        switch (kind) {
        case GameBonus::Invisibility: sound = InvisibilitySound; break;
        case GameBonus::Time: sound = TimeSound; break;
        case GameBonus::Invulnerability: sound = ShieldSound; break;
        case GameBonus::UnlimitedAmmo: sound = AmmoSound; break;
        }
    }
    CDSAudioPlayer::PlayAndRelease(
        CDSAudioBank::TriggerBankSample(CDSAudioPlayer::EffectsChannel, 0, sound, _Globals::ComputeSpatialPan(&actor->bounds), 0, true), false);
    SetAmbientMode(WaitingForBonus);
}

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
        int y = rand() * (GameArea::Height + 1 - height) / (RAND_MAX + 1);
        int x = rand() * (GameArea::Width + 1 - width) / (RAND_MAX + 1);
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

void CGaming::RegisterEntity(CGameView* entity) {
    CGaming_AddEntity(entity, GameLayer::ByDepth);
    PlaceAtSafeLocation(entity);
}

void CGaming::CreateAnimation(CAnim** result, uint resourceId, bool registerEntity) {
    CDSObject* resource = App()->GetGame()->GetResource(resourceId);
    CDSStreamReference<IDSVideoSource> sequence(resource, videoSourceInterface);
    *result = new CAnim(0, 0, sequence, IDSAnim::PlayOnShow | IDSAnim::Repeat);
    (*result)->SetDepthOffset(0);
    if (registerEntity)
        RegisterEntity(*result);
}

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

int CGaming::CExplosion_CollectLandminesInBlastRect(const RECT* area, CGameView** hits) {
    int count = 0;
    CGameView* view = static_cast<CGameView*>(entityRoot->GetFirstChild());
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

void CGaming::LoadBackgroundMusic(const CDsString& path) {
    try {
        CDSStreamRef file(path.OpenFile(IDSStream::Read));
        CDSStreamReference<CDSWavStream> wav(new CDSWavStream);
        wav->Deserialize(file);
        musicSource.Reset(wav);
        musicSource->AddRef();
        musicPlayer.Reset(new CDSAudioPlayer);
        musicPlayer->CDSAudioPlayer_Init(musicSource, 0, 0, CDSAudioPlayer::MusicChannel);
    } catch (CDSException*) {
        musicSource.Clear();
        musicPlayer.Clear();
        throw;
    }
}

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
            CDSStreamRef file(path.OpenFile(IDSStream::Write | IDSStream::Truncate));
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
            file.Clear();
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

void CGaming::SetMusicAndSoundBank(uint music, uint bank) {
    musicId = music;
    if (bank)
        soundBank.Reset(static_cast<CDSAudioBank*>(App()->GetGame()->GetResource(bank)));
}

CGaming::CGaming(CGame* owner) {
    bounds.SetOrigin(0, 0);
    bounds.SetCorner(CBulanci::ScreenWidth, CBulanci::ScreenHeight);
    memset(objects, 0, sizeof(objects));
    game = owner;
    playbackPosition = 0;
    musicEnabled = true;
    firstForegroundEntity = 0;
    firstSortedEntity = 0;
    pendingCloseCommand = NoCloseCommand;
    EnableEvents(CDSEventRecord::AllEvents);
    EnableOptions(Focusable);
    srand(game->RandomSeed());
    weaponCount = BasicWeaponCount;
    if (owner->config.supportsWeaponMode && owner->round.weaponMode == CBulanciConfigStore::AllWeapons)
        weaponCount = CWeapon::KindCount;
    IDSStorage* resources = dsApp->resources;
    pendingEndSounds = 0;
    pauseAudio.Reset(CBulanci::CreateAudioPlayerFromResource(CDSAudioPlayer::MusicChannel, PauseMusic, 0, 0, false));
    effectsBank.Reset(static_cast<CDSAudioBank*>(resources->GetResource(EffectsBank, 0)));
    for (int i = 0; i < ShotFrameCount; ++i)
        bulletFrames[i].AssignResource(resources->GetResource(bulletFrameKeys[i], 0));
    musicId = 0;
    bonuses[GameBonus::Invisibility] = 0;
    bonuses[GameBonus::Invulnerability] = 0;
    bonuses[GameBonus::UnlimitedAmmo] = 0;
    bonuses[GameBonus::Time] = 0;
    bonusState = WaitingForBonus;
    entityRoot = new CDSView(CDSRect(0, 0, GameArea::Width, GameArea::Height));
    entityRoot->EnableEvents(CDSEventRecord::Broadcast);
    scorePanel = 0;
    CGame* current = game;
    uint levelKey = current->FindResourceByName(current->level)->key;
    script.Reset(static_cast<CLevelScript*>(App()->GetGame()->GetResource(levelKey)));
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
            scorePanel->UpdatePlayerAmmoStrip(PlayerAt(slot));
    } catch (CDSException*) {
        entityRoot->ReleaseObject();
        FreeDangerZones();
        throw;
    }
    pauseDialog = new CPauseDlg(game);
    CDSView_AddChild(pauseDialog, 0);
}

void* CGaming::CreateObject() {
    return new CGaming;
}

void CGaming::SpawnSpecialPickupIfAllowed(bool force) {
    if (!force && game->FirstLocalPlayer())
        return;
    if (weaponCount == BasicWeaponCount && game->PlayerCount() == 1)
        return;
    SpawnPickupAndBroadcast(1);
}

ClassRegEntry gamingClass(CGaming::ClassId, &viewClass, CGaming::CreateObject);

CDSInterfaceLink gamingUpdatedLink(&gamingClass, &updatedInterface,
    CastClassInterface<CGaming, IDSUpdated>);
