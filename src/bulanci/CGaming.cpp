#include "CGaming.h"
#include "CDSApp.h"
#include "GameResource.h"
#include "CDSCollection.h"
#include "CDSAllocator.h"
#include "CDSVideoPlayer.h"
#include <string.h>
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
#include "GameSound.h"
#include "CShot.h"
#include <limits.h>
#include "DSRandom.h"
#include <stdlib.h>
#include "CBulanci.h"
#include "CPauseDlg.h"
#include "CAnim.h"
#include "IDSVideoSource.h"
#include "CTeleportPoint.h"
#include "CDSWavStream.h"
#include "CDSFileStream.h"
#include "CDSException.h"
#include "CLoadingLevel.h"
#include "CMsgDialog.h"

inline CGameView* CGaming::FirstEntity() const {
    return static_cast<CGameView*>(entityRoot->GetFirstChild());
}

inline CBulanek* CGaming::PlayerAt(uchar slot) {
    return static_cast<CBulanek*>(EntityAt(slot));
}

const int bulletFrameKeys[] = {
    GameResource::BulletLeft, GameResource::BulletRight, GameResource::BulletUp, GameResource::BulletDown,
    GameResource::BuckshotLeft, GameResource::BuckshotRight, GameResource::BuckshotUp, GameResource::BuckshotDown,
    GameResource::RocketLeft, GameResource::RocketRight, GameResource::RocketUp, GameResource::RocketDown,
    GameResource::BurstLeft, GameResource::BurstRight, GameResource::BurstUp, GameResource::BurstDown
};

void CGaming::TriggerLevelScriptSound(uchar slot, int sound) {
    CGameView* entity = FindEntity(slot);
    if (entity) {
        CDSRect area(0, 0, 0, 0);
        if (entity->GetObjectClassTable()->id == CObstacle::ClassId)
            entity->GetWorldCollisionRect(&area);
        else
            area = entity->bounds;
        CDSAudioPlayer::PlayAndRelease(CDSAudioBank::TriggerBankSample(
            CDSAudioPlayer::EffectsChannel, soundBank, sound, GameSound::GetPan(&area)));
    } else {
        CDSAudioPlayer::PlayAndRelease(
            CDSAudioBank::TriggerBankSample(CDSAudioPlayer::EffectsChannel, soundBank, sound));
    }
}

void CGaming::SpawnBulletAndPlaySound(const POINT& origin, uchar direction, uchar slot, uchar flags,
                                      const RECT* area, const CDSCollection* frames) {
    PostEvent(CDSEventRecord::Notify, GameEvent::RemoveExpiredShots, 0, 0);
    uchar kind = flags & ShotMask;
    if (kind) {
        CShot* shot = new CShot(origin, this, direction, slot, static_cast<CShot::Type>(kind - 1), frames);
        shots.Insert(shot, 0, true);
        AddEntity(shot, GameLayer::ByDepth);
    }
    int sound;
    switch (flags & SoundMask) {
    case PistolSound:
        sound = CWeapon::PistolFire;
        break;
    case ShotgunSound:
        sound = CWeapon::ShotgunFire;
        break;
    case EmptySound:
        sound = CWeapon::PistolEmpty;
        break;
    default:
        return;
    }
    CDSAudioPlayer::PlayAndRelease(CDSAudioBank::TriggerBankSample(
        CDSAudioPlayer::EffectsChannel, NULL, sound, GameSound::GetPan(area)));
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
    SetInsertLayer(GameLayer::ByDepth);
    uchar count = game->PlayerCount();
    for (uchar slot = 0; slot < count; ++slot)
        SpawnPlayerAtSlot(slot);
    if (count == 1) {
        for (uchar slot = GameSlot::Bot; slot < GameSlot::Count; ++slot)
            SpawnPlayerAtSlot(slot);
    }
}

void CGaming::UpdateRoundState(CBulanek* actor) {
    enum { NoLeaderDeaths = 99999 };
    TickPlayerCollisions(actor);
    uchar slot = actor->slot;
    int playerDeaths = actor->deathCount;
    game->SetPlayerDeathCount(slot, playerDeaths);
    uint limit;
    CBulanciConfigStore::GameType mode = game->GetModeAndScoreLimit(limit);
    if (mode != CBulanciConfigStore::ScoreLimit && scorePanel)
        scorePanel->UpdatePlayerScore(slot, true);
    if (mode != CBulanciConfigStore::DeathLimit)
        return;

    CBulanek* leader = 0;
    int fewestDeaths = NoLeaderDeaths;
    uchar eliminated = 0;
    for (uchar i = game->PlayerCount(); i;) {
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
    if (game->IsHost() && eliminated + 1 >= game->PlayerCount())
        PostEvent(CDSEventRecord::Command, GameEvent::RoundComplete, 1, 0);
}

void CGaming::SpawnPlayer(uchar slot, int color, int hits, int speedPercent, int weapon) {
    CBulanek* actor = new CBulanek(game, slot, this, GameDirection::Left, color, hits, speedPercent, weapon);
    AddEntity(actor, GameLayer::Current);
    RegisterObjectAtSlot(actor, slot);
    PlaceAtSafeLocation(actor);
    actor->SetFacingTrack(DSRandom::Below(GameDirection::Count), false);
}

void CGaming::SpawnPlayerAtSlot(uchar slot) {
    SpawnPlayer(slot, CBulanek::RandomColor, 1, CBulanek::NormalSpeedPercent, CWeapon::Pistol);
}

void CGaming::SendZoneEvent(DangerZoneNode* zone, bool entered) {
    if (zone->owner)
        zone->owner->SendEvent(CDSEventRecord::Notify, entered ? GameEvent::EnterZone : GameEvent::LeaveZone,
                               GameEvent::ZoneData(zone), 0);
}

void CGaming::SetBonusState(BonusState mode) {
    bonusState = mode;
    switch (mode) {
    case WaitingForBonus:
        SetEventDelayMs(BonusTimer, BonusDelayMs);
        break;
    case BonusVisible:
        SetEventDelayMs(BonusTimer, BonusLifetimeMs);
        break;
    }
    if (GetEventSlot(BonusTimer)->IsSuspended())
        ResumeSlot(BonusTimer, EventSlot::Now);
    SetEventLastFireMs(BonusTimer, EventSlot::Now);
}

void CGaming::FreeDangerZones() {
    for (int count = dangerZones.size; count;)
        delete dangerZones.Get<DangerZoneNode>(--count);
    dangerZones.Clear();
}

void CGaming::DispatchZoneTransition(uint slot, DangerZoneNode* zone, bool entered) {
    uint actor = slot;
    if (slot > GameSlot::LastPlayer)
        actor = DangerZoneNode::OpponentBitBase - slot;
    if (entered) {
        zone->state |= 1u << slot;
        if (zone->flags & DangerZoneNode::Script) {
            int args[] = { zone->id, actor };
            script->CallExport(LevelEvent::EnterZone, _countof(args), args);
        } else {
            SendZoneEvent(zone, true);
        }
    } else {
        zone->state &= ~(1u << slot);
        if (zone->flags & DangerZoneNode::Script) {
            int args[] = { zone->id, actor };
            script->CallExport(LevelEvent::LeaveZone, _countof(args), args);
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

void CGaming::OnScriptImageNotify(CGameView* view, ushort marker) {
    int args[] = { view->slot, marker };
    script->CallExport(LevelEvent::ImageNotify, _countof(args), args);
}

int CGaming::OnScriptHit(uchar victim, uchar attacker, uchar flags) {
    int args[] = { victim, attacker, flags & GameDirection::Mask };
    return script->CallExport(LevelEvent::Hit, _countof(args), args);
}

void CGaming::OnScriptHitSuccess(uchar attacker, uchar victim) {
    int args[] = { attacker, victim };
    script->CallExport(LevelEvent::HitSuccess, _countof(args), args);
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
        for (uint slot = game->PlayerCount(); slot;)
            CheckTraceAreasForSlot(--slot, zone);
        for (uint slot = GameSlot::Count; slot > GameSlot::Bot;)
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
            for (uchar slot = GameSlot::Pickup + GameSlot::PickupCount; slot > GameSlot::Pickup;) {
                --slot;
                if (actor->OverlapsEntity(FindEntity(slot)))
                    actor->ApplyPickup(CWeapon::FromPickup, slot);
            }
        }
        if (game->PlayerCount() == 1) {
            if (actor->OverlapsEntity(bonuses[GameBonus::Invisibility]))
                CollectBonus(actor, bonuses[GameBonus::Invisibility], GameBonus::Invisibility);
            if (actor->OverlapsEntity(bonuses[GameBonus::Time]))
                CollectBonus(actor, bonuses[GameBonus::Time], GameBonus::Time);
            if (actor->OverlapsEntity(bonuses[GameBonus::Invulnerability]))
                CollectBonus(actor, bonuses[GameBonus::Invulnerability], GameBonus::Invulnerability);
            if (actor->OverlapsEntity(bonuses[GameBonus::UnlimitedAmmo]))
                CollectBonus(actor, bonuses[GameBonus::UnlimitedAmmo], GameBonus::UnlimitedAmmo);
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

void CGaming::ResolvePlayerHit(uchar slot, uchar owner, uchar hitFlags, CDSImage::Point* coords,
                               bool notify) {
    if (notify && IsPlayerSlotOccupied(slot))
        game->SendPlayerHit(slot, owner, hitFlags, coords);
    int credit = 1;
    if (slot != GameSlot::None) {
        if (IsPlayerSlotOccupied(slot) && !notify)
            EntityAt(slot)->SetPosition(coords->x, coords->y);
        SendScriptEvent(
            slot, GameEvent::Hit, GameEvent::HitData(owner, hitFlags), GameEvent::HitCreditData(credit));
    }
    if (owner != GameSlot::None && credit)
        SendScriptEvent(owner, GameEvent::Kill, slot, 0);
}

CWeapon::Kind CGaming::GetWeaponKindAtSlot(uchar slot) {
    if (IsPlayerSlotOccupied(slot))
        return PlayerAt(slot)->GetActiveWeaponKind();
    return CWeapon::Pistol;
}

bool CGaming::TryGetPlayerCoords(uchar slot, CDSImage::Point* coords) {
    if (IsPlayerSlotOccupied(slot)) {
        if (!PlayerAt(slot)->IsLocalPlayer())
            return false;
        const RECT& rect = EntityAt(slot)->bounds;
        coords->x = rect.left;
        coords->y = rect.top;
    }
    return true;
}

bool CGaming::OnKeyDown(uchar key, bool) {
    if (game->AppendKeyToInputBuffer(key, true))
        return true;
    if (key == VK_ESCAPE) {
        game->SetLocalPauseState(true);
        return true;
    }
    return false;
}

bool CGaming::OnKeyUp(uchar key, bool) {
    return game->AppendKeyToInputBuffer(key, false);
}

CGameView* CGaming::EntityAt(uchar slot) {
    return objects[slot];
}

bool CGaming::EndSoundsFinished() {
    if (pendingEndSounds)
        return false;
    return true;
}

void CGaming::PostRespawnForDeadPlayer() {
    for (int i = 0; i < GameSlot::PlayerCount; ++i) {
        CBulanek* player = static_cast<CBulanek*>(objects[GameSlot::Vampire + i]);
        if (player && player->death) {
            PostEvent(CDSEventRecord::Notify, GameEvent::Respawn, GameEvent::RespawnData(player), 0);
            return;
        }
    }
}

int CGaming::CountActiveEntities() {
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

void CGaming::ShowBonus(GameBonus::Kind bonus, uchar player, bool remote) {
    if (bonus < GameBonus::Time && scorePanel) {
        entityRoot->SendEvent(
            CDSEventRecord::Broadcast, GameEvent::StartBonus, GameEvent::BonusData(bonus, player), remote);
        scorePanel->SendEvent(
            CDSEventRecord::Broadcast, GameEvent::StartBonus, GameEvent::BonusData(bonus, player), remote);
    }
}

void CGaming::HideBonus(GameBonus::Kind bonus, uchar player, bool remote) {
    if (scorePanel) {
        scorePanel->SendEvent(
            CDSEventRecord::Broadcast, GameEvent::EndBonus, GameEvent::BonusData(bonus, player), remote);
        entityRoot->SendEvent(
            CDSEventRecord::Broadcast, GameEvent::EndBonus, GameEvent::BonusData(bonus, player), remote);
    }
}

IDSImage* CGaming::LookupBulletFrameStrip(uchar direction, const CDSCollection* frames, uchar kind) {
    if (!frames)
        return bulletFrames[direction + kind * GameDirection::Count];
    return static_cast<CDSObject*>((*frames)[direction])->TryCast<IDSImage>();
}

void CGaming::OnRemoteReload(uchar slot) {
    PlayerAt(slot)->ReloadPistol();
}

void CGaming::OnRemotePickup(uchar slot, uchar kind, uchar itemSlot) {
    PlayerAt(slot)->ApplyPickup(kind, itemSlot);
}

void CGaming::OnRemoteSpecialPickup(uchar slot) {
    PlayerAt(slot)->ApplyPickup(CWeapon::Shotgun, GameSlot::Pickup);
}

void CGaming::OnRemoteRespawn(uchar slot, uchar direction, const CDSImage::Point* position) {
    PlayerAt(slot)->Respawn(true, direction, position);
}

void CGaming::OnRemotePrimaryAction(uchar slot) {
    PlayerAt(slot)->TriggerPrimaryActionAndBroadcast();
}

void CGaming::DetachEntity(CGameView* entity) {
    if (entity && entity->parent) {
        if (entity == firstSortedEntity)
            firstSortedEntity = static_cast<CGameView*>(entity->GetNextSibling());
        if (entity == firstForegroundEntity)
            firstForegroundEntity = entity->GetNextSibling();
        RegisterObjectAtSlot(entity, GameSlot::None);
        entityRoot->DetachChild(entity);
        entity->gaming = 0;
    }
}

void CGaming::ShowCountdown(ushort seconds) {
    enum { CountdownBeepSeconds = 5 };
    if (seconds >= 1 && seconds <= CountdownBeepSeconds)
        CDSAudioPlayer::PlayAndRelease(GameSound::CreateCue(CDSAudioBank::CountdownSample));
    CDsString text;
    text.Assign(seconds);
    if (scorePanel)
        scorePanel->SetRoundTimerText(text);
    if (game->IsHost()) {
        game->SendCountdown(seconds);
        if (!seconds)
            PostEvent(CDSEventRecord::Command, GameEvent::RoundComplete, 1, 0);
    }
}

void CGaming::EquipPlayerWeapon(uchar slot, uchar kind) {
    PlayerAt(slot)->EquipWeapon(static_cast<CWeapon::Kind>(kind));
}

void CGaming::ReceiveCustomScriptPayload(IDSStream* stream) {
    int args[] = { reinterpret_cast<int>(stream) };
    script->CallExport(LevelEvent::Receive, _countof(args), args);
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
    while (CGameView* entity = FirstEntity())
        DestroyEntity(entity);
}

void CGaming::RemovePickups() {
    DetachEntity(bonuses[GameBonus::Invisibility]);
    DetachEntity(bonuses[GameBonus::Invulnerability]);
    DetachEntity(bonuses[GameBonus::UnlimitedAmmo]);
    DetachEntity(bonuses[GameBonus::Time]);
    SetBonusState(WaitingForBonus);
}

void CGaming::ReleasePickup(CAnim*& pickup) {
    ClearEntity(pickup);
}

void CGaming::RemoveExpiredShots() {
    for (int count = shots.size; count;) {
        CShot* shot = shots.Get<CShot>(--count);
        if (shot->IsExpired()) {
            shots.RemoveRange(count, 1);
            DestroyEntity(shot);
        }
    }
}

CGaming::CGaming() {}

ClassRegEntry* CGaming::GetObjectClassTable() {
    return &classInfo;
}

void CGaming::RemoveTeleportPoints(CBulanek* actor) {
    int removed = 0;
    for (int i = teleportPoints.size; i;) {
        CTeleportPoint* point = teleportPoints.Get<CTeleportPoint>(--i);
        if (point->Targets(actor)) {
            teleportPoints.RemoveRange(i, 1);
            DestroyEntity(point);
            if (++removed == 2)
                break;
        }
    }
}

void CGaming::ShowRandomPickup() {
    enum { RollCount = UCHAR_MAX + 1, BonusWeight = RollCount / GameBonus::Count };
    int roll = DSRandom::Below(RollCount);
    switch (roll / BonusWeight) {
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
    SetBonusState(BonusVisible);
}

void CGaming::RetestTraceAreasForEntity(CBulanek* actor) {
    if (next) {
        CDSRect area(0, 0, 0, 0);
        actor->GetWorldCollisionRect(&area);
        bool invisible = actor->invisible;
        uint slot = actor->slot;
        for (int count = dangerZones.size; count;) {
            DangerZoneNode* zone = dangerZones.Get<DangerZoneNode>(--count);
            CheckTraceAreasForEntity(zone, slot, &area, invisible);
        }
    }
}

void CGaming::CollectPauseTimers(CDynPtrArray* entries) {
    if (game->PlayerCount() == 1 && !GetEventSlot(BonusTimer)->IsSuspended())
        PauseEntry::Append(entries, GetEventSlot(BonusTimer));
    if (game->IsHost() && weaponCount > BasicWeaponCount)
        PauseEntry::Append(entries, GetEventSlot(WeaponTimer));
    if (game->IsHost() && GetEventSlot(VampireTimer) && !GetEventSlot(VampireTimer)->IsSuspended())
        PauseEntry::Append(entries, GetEventSlot(VampireTimer));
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
    GameSound::effectsBank.Clear();
}

void CGaming::OnShow(bool shown) {
    CDSView::OnShow(shown);
    if (shown) {
        script->CallExport(LevelEvent::Start, 0, 0);
        if (musicPlayer)
            musicPlayer->Play(true);
        if (game->IsHost() && game->GetRoundSettings().gameType == CBulanciConfigStore::TimeLimit)
            game->StartCountdown();

        uchar count = game->PlayerCount();
        while (count)
            RetestTraceAreasForEntity(PlayerAt(--count));
        if (FindEntity(GameSlot::Count - 1)) {
            for (uchar remaining = GameSlot::BotCount; remaining; --remaining)
                RetestTraceAreasForEntity(PlayerAt(GameSlot::Count - remaining));
        }

        if (game->IsHost() && weaponCount > BasicWeaponCount) {
            uint delay = WeaponDelayMs;
            if (game->PlayerCount() == 1)
                delay = TrainingWeaponDelayMs;
            RegisterEventSlot(WeaponTimer, delay, EventSlot::Periodic);
        }
        CGame* current = game;
        if (current->IsHost() &&
            current->FindLevelByGuid(current->LevelGuid())->key == GameResource::VampireLevel)
            RegisterEventSlot(VampireTimer, VampireDelayMs, EventSlot::Periodic);
    } else if (musicPlayer) {
        musicPlayer->Stop(true);
    }
}

void CGaming::RunPauseDialog() {
    game->BeginMessageBuffering();
    uchar saved[CDSApp::KeyCount];
    memcpy(saved, dsApp->GetKeyboardState(), sizeof(saved));
    saved[VK_ESCAPE] = CDSApp::KeyDown;

    CDynPtrArray entries;
    CollectPauseTimers(&entries);
    CGameView* view = FirstEntity();
    while (view) {
        view->QueuePlayback(&entries);
        view = static_cast<CGameView*>(view->GetNextSibling());
    }
    game->CollectPauseTimers(&entries);
    script->QueueActiveTimers(&entries);
    for (int i = CDSAudioPlayer::ActiveCount(); i;) {
        CDSAudioPlayer* player = CDSAudioPlayer::ActivePlayer(--i);
        if (player->IsActive())
            PauseEntry::Append(&entries, player);
    }

    for (int i = entries.size; i;) {
        PauseEntry* entry = entries.Get<PauseEntry>(i - 1);
        PauseEntry::Kind kind = entry->kind;
        --i;
        switch (kind) {
        case PauseEntry::Video:
            entry->VideoPlayer()->SuspendClock();
            break;
        case PauseEntry::Timer: {
            IDSUpdated::EventSlot* slot = entry->TimerSlot();
            slot->owner->SuspendSlot(slot->index);
            break;
        }
        case PauseEntry::Audio: {
            CDSAudioPlayer* player = entry->AudioPlayer();
            player->AddRef();
            player->Stop(false);
            break;
        }
        }
    }

    uint pausedAt = CDSApp::GetElapsedTime();
    CBulanci::GetApp()->cursor = CBulanci::GunCursor;
    RefreshInputChainCursor();
    pauseAudio->Play(true);
    pauseDialog->DoModal(0);
    pauseAudio->Stop(true);
    CBulanci::GetApp()->cursor = CBulanci::HiddenCursor;
    RefreshInputChainCursor();

    for (int i = entries.size; i;) {
        PauseEntry* entry = entries.Get<PauseEntry>(--i);
        switch (entry->kind) {
        case PauseEntry::Video:
            entry->VideoPlayer()->ResumeClock();
            break;
        case PauseEntry::Timer: {
            IDSUpdated::EventSlot* slot = entry->TimerSlot();
            slot->owner->ResumeSlot(slot->index, pausedAt);
            break;
        }
        case PauseEntry::Audio: {
            CDSAudioPlayer* player = entry->AudioPlayer();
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

void CGaming::OnCommand(ushort message, uint first, uint second) {
    if (message & CDSEventRecord::CloseMask) {
        if (pendingCloseCommand == NoCloseCommand) {
            pendingCloseCommand = message;
            game->EndRound(message == CDSEventRecord::Quit || first != 0, message);
            ++pendingEndSounds;
            CDSAudioPlayer::PlayAndRelease(CDSAudioBank::TriggerBankSample(
                CDSAudioPlayer::EffectsChannel, NULL, CDSAudioBank::StartStopSample, DSBPAN_CENTER, this));
            while (!EndSoundsFinished())
                dsApp->PumpTick();
            EndModal(pendingCloseCommand);
        } else if (message == CDSEventRecord::Quit) {
            pendingCloseCommand = message;
        }
    } else if (message == GameEvent::ShowPauseDialog && pendingCloseCommand == NoCloseCommand) {
        RunPauseDialog();
    } else {
        CDSView::OnCommand(message, first, second);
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
        enum { WeaponSpawnThreshold = 80 };
        if (DSRandom::Below(101) < WeaponSpawnThreshold)
            SpawnRandomPickup();
    } else if (index == VampireTimer) {
        PostRespawnForDeadPlayer();
    }
}

void CGaming::RespawnPlayer(CBulanek* actor) {
    enum { VampireSpawnDenominator = 3 };
    static bool respawningExtraPlayer;
    actor->Respawn(false, DSRandom::Below(GameDirection::Count), 0);
    RetestTraceAreasForEntity(actor);
    if (!respawningExtraPlayer && actor->IsVampireSlot() && DSRandom::Below(VampireSpawnDenominator) == 0) {
        respawningExtraPlayer = true;
        int count = CountActiveEntities();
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
        RemoveTeleportPoints(CDSEventRecord::Sender<CBulanek>(first));
        break;
    case GameEvent::Respawn:
        RespawnPlayer(GameEvent::RespawnTarget(first));
        break;
    case CDSEventRecord::AppDeactivated:
        game->SetLocalPauseState(true);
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
    CBulanciConfigStore::GameType mode = game->GetModeAndScoreLimit(limit);
    if (mode != CBulanciConfigStore::DeathLimit && scorePanel)
        scorePanel->UpdatePlayerScore(slot, true);
    if (mode != CBulanciConfigStore::ScoreLimit)
        return;

    CBulanek* leader = 0;
    int best = 0;
    for (uchar i = game->PlayerCount(); i;) {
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
        if (game->IsHost() && static_cast<uint>(best) == limit)
            PostEvent(CDSEventRecord::Command, GameEvent::RoundComplete, 1, 0);
    }
}

int CGaming::CollectEntitiesInRect(const RECT* area, CGameView** hits, bool excludeFireThrough) {
    CDSRect collision(0, 0, 0, 0);
    int count = 0;
    CGameView* view = FirstEntity();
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
        view = static_cast<CGameView*>(view->GetNextSibling());
    }
    return count;
}

void CGaming::InsertEntityByDepth(CGameView* entity) {
    int depth = entity->GetDrawDepth();
    CGameView* anchor = 0;
    CGameView* current = entity;
    while (current != firstSortedEntity) {
        current = static_cast<CGameView*>(current->GetPreviousSibling());
        if (current->GetDrawDepth() <= depth)
            break;
        anchor = current;
    }
    if (anchor) {
        if (anchor == firstSortedEntity)
            firstSortedEntity = entity;
        entity->MoveBefore(anchor);
        return;
    }
    current = static_cast<CGameView*>(entity->GetNextSibling());
    while (current != firstForegroundEntity && current->GetDrawDepth() < depth) {
        anchor = current;
        current = static_cast<CGameView*>(current->GetNextSibling());
    }
    if (anchor) {
        if (entity == firstSortedEntity)
            firstSortedEntity = static_cast<CGameView*>(entity->GetNextSibling());
        entity->MoveAfter(anchor);
    }
}

void CGaming::CollectBonus(CBulanek* actor, CGameView* item, uint bonusIndex) {
    DetachEntity(item);
    actor->CollectBonus(static_cast<GameBonus::Kind>(bonusIndex));
    int sound = OpponentBonusSound;
    if (!actor->slot) {
        switch (bonusIndex) {
        case GameBonus::Invisibility:
            sound = InvisibilitySound;
            break;
        case GameBonus::Time:
            sound = TimeSound;
            break;
        case GameBonus::Invulnerability:
            sound = ShieldSound;
            break;
        case GameBonus::UnlimitedAmmo:
            sound = AmmoSound;
            break;
        }
    }
    CDSAudioPlayer::PlayAndRelease(CDSAudioBank::TriggerBankSample(
        CDSAudioPlayer::EffectsChannel, NULL, sound, GameSound::GetPan(&actor->bounds)));
    SetBonusState(WaitingForBonus);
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
        int y = DSRandom::Below(GameArea::Height + 1 - height);
        int x = DSRandom::Below(GameArea::Width + 1 - width);
        RECT column = { 0, y, width, y + height };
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
    AddEntity(entity, GameLayer::ByDepth);
    PlaceAtSafeLocation(entity);
}

void CGaming::CreateAnimation(CAnim** result, uint resourceId, bool registerEntity) {
    CDSObject* resource = CBulanci::GetApp()->GetGame()->GetResource(resourceId);
    CDSReference<IDSVideoSource> sequence(resource, IDSVideoSource::interfaceInfo);
    *result = new CAnim(0, 0, sequence, IDSAnim::PlayOnShow | IDSAnim::Repeat);
    (*result)->SetDepthOffset(0);
    if (registerEntity)
        RegisterEntity(*result);
}

bool CGaming::CreateTeleportPair(CBulanek* actor, int x, int y, bool force) {
    CDSRect previous(0, 0, 0, 0), proposed(0, 0, 0, 0), overlap(0, 0, 0, 0);
    if (x != CBulanek::RandomDestination) {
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
    AddEntity(source, GameLayer::ByDepth);
    CTeleportPoint* destination = new CTeleportPoint(actor, this, false);
    teleportPoints.Insert(destination, 0, true);
    AddEntity(destination, GameLayer::Current);
    if (x == CBulanek::RandomDestination) {
        PlaceAtSafeLocation(destination);
    } else {
        destination->GetWorldCollisionRect(&previous);
        destination->OffsetRectAndAdapt(x - previous.left, y - previous.top);
    }
    return true;
}

int CGaming::CollectMinesInRect(const RECT* area, CGameView** hits) {
    int count = 0;
    CGameView* view = FirstEntity();
    while (view) {
        if (view->GetObjectClassTable()->id == CMina::ClassId) {
            CDSRect clipped = view->bounds;
            if (!clipped.Intersect(*area).IsEmpty())
                hits[count++] = view;
        }
        view = static_cast<CGameView*>(view->GetNextSibling());
    }
    return count;
}

void CGaming::AddEntity(CGameView* entity, GameLayer::Type layer) {
    if (layer != GameLayer::Current)
        SetInsertLayer(layer);
    entity->gaming = this;
    switch (insertLayer) {
    case GameLayer::Foreground:
        entityRoot->AddChild(entity);
        if (!firstForegroundEntity)
            firstForegroundEntity = entity;
        if (!firstSortedEntity)
            firstSortedEntity = entity;
        break;
    case GameLayer::ByDepth:
        entityRoot->AddChild(entity, firstForegroundEntity);
        if (!firstSortedEntity || !firstSortedEntity->depthSorted)
            firstSortedEntity = entity;
        InsertEntityByDepth(entity);
        break;
    case GameLayer::Background:
        entityRoot->AddChild(entity, firstSortedEntity);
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
        CDSReference<CDSWavStream> wav(new CDSWavStream);
        wav->Deserialize(file);
        musicSource.Reset(wav);
        musicSource->AddRef();
        musicPlayer.Reset(new CDSAudioPlayer);
        musicPlayer->Init(musicSource, 0, 0, CDSAudioPlayer::MusicChannel);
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
    path.Format(L"%s%s.tmp", CDsString::TempDirectory(), CBulanci::GetApp()->GetGame()->LevelGuid());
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
        dsApp->AddChild(&loading);
        attached = true;
        dsApp->FrameBody();
        CDSObject* object = CBulanci::GetApp()->GetGame()->GetResource(musicId);
        CDSReference<IDSAudioSource> source(object, IDSAudioSource::interfaceInfo);
        bool opened = false;
        IDSAudioSource::Handle handle;
        try {
            CDSStreamRef file(path.OpenFile(IDSStream::Write | IDSStream::Truncate));
            file->WriteBytes(&source->format, sizeof(source->format));
            uint remaining = source->format.byteLength;
            handle = source->Open();
            opened = true;
            enum { MusicBufferSize = 16 * 1024 };
            uchar buffer[MusicBufferSize];
            while (remaining) {
                uint size = remaining < sizeof(buffer) ? remaining : sizeof(buffer);
                source->Read(handle, buffer, size);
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
        CMsgDialog::ShowModal(error->GetMessageText());
        error->ReleaseObject();
    }
}

void CGaming::SetMusicAndSoundBank(uint music, uint bank) {
    musicId = music;
    if (bank)
        soundBank.Reset(static_cast<CDSAudioBank*>(CBulanci::GetApp()->GetGame()->GetResource(bank)));
}

CGaming::CGaming(CGame* owner) {
    bounds.SetOrigin(0, 0);
    bounds.SetCorner(CBulanci::ScreenWidth, CBulanci::ScreenHeight);
    memset(objects, 0, sizeof(objects));
    game = owner;
    reservedValue = 0;
    reservedFlag = true;
    firstForegroundEntity = 0;
    firstSortedEntity = 0;
    pendingCloseCommand = NoCloseCommand;
    EnableEvents(CDSEventRecord::AllEvents);
    EnableOptions(Focusable);
    srand(game->RandomSeed());
    weaponCount = BasicWeaponCount;
    if (owner->SupportsWeaponMode() &&
        owner->GetRoundSettings().weaponMode == CBulanciConfigStore::AllWeapons)
        weaponCount = CWeapon::KindCount;
    IDSStorage* resources = dsApp->resources;
    pendingEndSounds = 0;
    pauseAudio.Reset(CBulanci::CreateAudioPlayerFromResource(
        CDSAudioPlayer::MusicChannel, GameResource::PauseMusic, 0, 0, false));
    GameSound::effectsBank.Reset(resources->GetResourceAs<CDSAudioBank>(GameResource::EffectsBank));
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
    uint levelKey = current->FindLevelByGuid(current->LevelGuid())->key;
    script.Reset(static_cast<CLevelScript*>(CBulanci::GetApp()->GetGame()->GetResource(levelKey)));
    script->Detach();
    script->Bind(this, game);
    script->CallExport(LevelEvent::Initialize, 0, 0);
    try {
        if (weaponCount == BasicWeaponCount)
            SpawnSpecialPickupIfAllowed(true);
        if (game->PlayerCount() == 1) {
            CreateAnimation(&bonuses[GameBonus::Invisibility], GameResource::InvisibilityBonus, false);
            CreateAnimation(&bonuses[GameBonus::Invulnerability], GameResource::ShieldBonus, false);
            CreateAnimation(&bonuses[GameBonus::UnlimitedAmmo], GameResource::AmmoBonus, false);
            CreateAnimation(&bonuses[GameBonus::Time], GameResource::TimeBonus, false);
            RegisterEventSlot(BonusTimer, 0, EventSlot::Periodic);
            SetBonusState(WaitingForBonus);
        }
        AddChild(GetEntityRoot());
        scorePanel = new CPanel(game);
        AddChild(scorePanel);
        for (uchar slot = 0; slot < game->PlayerCount(); ++slot)
            scorePanel->UpdatePlayerAmmoStrip(PlayerAt(slot));
    } catch (CDSException*) {
        entityRoot->ReleaseObject();
        FreeDangerZones();
        throw;
    }
    pauseDialog = new CPauseDlg(game);
    AddChild(pauseDialog);
}

void* CGaming::CreateObject() {
    return new CGaming;
}

void CGaming::SpawnSpecialPickupIfAllowed(bool force) {
    if (!force && !game->IsHost())
        return;
    if (weaponCount == BasicWeaponCount && game->PlayerCount() == 1)
        return;
    SpawnPickupAndBroadcast(CWeapon::Shotgun);
}

ClassRegEntry CGaming::classInfo(ClassId, &CDSView::classInfo, CreateObject);

CDSInterfaceLink CGaming::updatedLink(&classInfo, &IDSUpdated::interfaceInfo,
    CastClassInterface<CGaming, IDSUpdated>);

int CGaming::RandomRange(int lower, int upper) {
    return DSRandom::Between(lower, upper);
}
