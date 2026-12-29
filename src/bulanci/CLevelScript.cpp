#include "CLevelScript.h"
#include "CGame.h"
#include "CGameView.h"
#include "CGaming.h"
#include "CAnim.h"
#include "CBulanek.h"
#include "CDSAudioBank.h"
#include "CDSAudioPlayer.h"
#include "_Globals.h"
#include "CWeapon.h"
#include "CObstacle.h"
#include "CMina.h"
#include "CBulanci.h"
#include "CDSException.h"
#include "CDSFlxFile.h"
#include "CDSClassRegistry.h"
#include "CDSRect.h"
#include <stdlib.h>

static const uint pickupAnimationIds[CWeapon::KindCount] = {
    0xffffffff, 0x100b3, 0x1010c, 0xffffffff, 0x100de, 0x100db
};

static CDSScript::Opcode levelOpcodes[] = {
    CLevelScript::OpCreateAnim, CLevelScript::OpCreateBitmap,
    CLevelScript::OpCreateObstacle, CLevelScript::OpSetObstacleBounds,
    CLevelScript::OpSetDepthOffset, CLevelScript::OpInsertPlayers,
    CLevelScript::OpInsertView, CLevelScript::OpSetInsertMode,
    CLevelScript::OpLoadPreface, CLevelScript::OpSetMusic,
    CLevelScript::OpSetActive, CLevelScript::OpBindToSlot,
    CLevelScript::OpResortDepth, CLevelScript::OpTranslateTo,
    CLevelScript::OpShowView, CLevelScript::OpHideView,
    CLevelScript::OpEvalSeq3, CLevelScript::OpGetSlot,
    CLevelScript::OpSetAnim, CLevelScript::OpPauseAnim,
    CLevelScript::OpPlaySlotSound, CLevelScript::OpSetAnimStopFrame,
    CLevelScript::OpFireShot, CLevelScript::OpRegisterTimer,
    CLevelScript::OpResumeTimer, CLevelScript::OpSuspendTimer,
    CLevelScript::OpReleaseTimer, CLevelScript::OpSetTimerDelay,
    CLevelScript::OpDefineDangerZone, CLevelScript::CLevelScriptOpExt_IsServer,
    CLevelScript::OpStrmSend, CLevelScript::OpSetCommStream,
    CLevelScript::CLevelScriptOpExt_IsNet, CLevelScript::OpSetOpacity,
    CLevelScript::OpSetViewImage, CLevelScript::OpPlayAnim,
    CLevelScript::OpSetTimerData, CLevelScript::OpGetTimerData,
    CLevelScript::OpDefineTraceArea, CLevelScript::OpKillObject,
    CLevelScript::OpTeleportPlayerTo, CLevelScript::OpRemoveView,
    CLevelScript::OpIsAnimationPlaying, CLevelScript::OpSeekAnim,
    CLevelScript::OpNewCollection, CLevelScript::OpCollectionCount,
    CLevelScript::OpCollectionResize, CLevelScript::OpCollectionGet,
    CLevelScript::OpArraySet, CLevelScript::OpCollectionRemove,
    CLevelScript::OpCollectionInsert, CLevelScript::OpFreeObject,
    CLevelScript::OpGetResource, CLevelScript::OpFireShotEx,
    CLevelScript::OpEnableFireThrough, CLevelScript::OpInsertVampires,
    CLevelScript::OpInsertOpponent, CLevelScript::OpCreateMine,
};
STATIC_ASSERT(sizeof(levelOpcodes) / sizeof(levelOpcodes[0]) == 58);

ClassRegEntry levelScriptClass(CLevelScript::ClassId, &scriptClass, CLevelScript::CreateObject);

CDSInterfaceLink levelScriptReferenced(&levelScriptClass, &referencedInterface,
    CastClassInterface<CLevelScript, IDSReferenced>);

CDSInterfaceLink levelScriptResource(&levelScriptClass, &resourceInterface,
    CastClassInterface<CLevelScript, IDSResource>);

CDSInterfaceLink levelScriptUpdated(&levelScriptClass, &updatedInterface,
    CastClassInterface<CLevelScript, IDSUpdated>);

void CGaming::InsertOpponent(int color, int hits, int speed, int weapon) {
    int count = CountScriptOpponents();
    if (count < GameSlot::PlayerCount) {
        CGaming_SetEntityRegisterMode(GameLayer::ByDepth);
        SpawnPlayer(static_cast<uchar>(GameSlot::Opponent + count), color, hits, speed, weapon);
    }
}

CGameView* CGaming::CGaming_GetObjectAtSlotSafe(uchar slot) {
    return slot < GameSlot::Count ? objects[slot] : NULL;
}

void CBulanek::OnTimer(uint index) {
    enum { FadeStep = 10 };
    switch (index) {
    case ReloadTimer:
        if (++reloadProgress == ReloadSteps) {
            Scheduler_SuspendSlot(ReloadTimer);
            if (IsLocalPlayer()) {
                CBulanek_ResetAmmoAndPlayReload();
                game->SendReload(slot);
            }
        } else if (weapon->GetKind() == CWeapon::Pistol) {
            RefreshHudWeaponStrip();
        }
        break;
    case FireTimer:
        TriggerPrimaryActionAndBroadcast();
        break;
    case TeleportTimer: {
        CWeapon* current = weapon;
        if (current->IsIdle())
            TeleportTo(-1, -1, false);
        break;
    }
    case WanderTimer: {
        CWeapon* current = weapon;
        if (current->IsIdle() && IsSpecialSlot()) {
            TryBotRandomAction();
            ArmSpecialSlotTimers();
        }
        break;
    }
    case AimTimer:
        if (zones[GameDirection::Left]) {
            for (int i = 0; i < GameDirection::Count; ++i) {
                if ((zones[i]->state & PlayerMask) &&
                        CheckSlotMaskCollisions(zones[i]->state & PlayerMask, zones[i]->id)) {
                    if (SetFacingTrack(zones[i]->id, false))
                        Scheduler_RegisterEventSlot(FireTimer, static_cast<uint>(ScaledDelayMs(200)), EventSlot::TrackTime);
                    break;
                }
            }
        }
        break;
    case FadeTimer:
        opacity += FadeStep;
        if (opacity > FullOpacityPercent) {
            opacity = FullOpacityPercent;
            Scheduler_SuspendSlot(FadeTimer);
        }
        Invalidate(NULL, false);
        break;
    }
}

void CBulanek::OnEvent(ushort message, uint first, uint second) {
    switch (message) {
    case GameEvent::Hit: {
        uint* killCredit = reinterpret_cast<uint*>(second);
        if (IsVisible() && !invulnerable) {
            bool killed = !IsSpecialSlot() || --hitsRemaining == 0;
            if (killed)
                OnDeath(static_cast<uchar>(first >> 8), static_cast<uchar>(first));
            else
                *killCredit = 0;
        } else {
            *killCredit = 0;
        }
        return;
    }
    case GameEvent::Kill: {
        uchar victim = static_cast<uchar>(first);
        if (gaming->IsPlayerSlotOccupied(victim)) {
            ++score;
            if (victim < GameSlot::PlayerCount)
                ++scoreBySlot[victim];
            gaming->UpdateScoreHud(this);
        }
        return;
    }
    case GameEvent::SyncWeapon:
        SyncWeaponFromSpawner();
        return;
    case GameEvent::SoundEnded: {
        CDSAudioPlayer* sound = reinterpret_cast<CDSAudioPlayer*>(first);
        if (deathSound == sound) {
            deathSound = NULL;
            delayedQuip = CDSAudioBank::TriggerBankSample(CDSAudioPlayer::EffectsChannel, NULL, GetDelayedQuipSlot(),
                _Globals::ComputeSpatialPan(&bounds), this, true);
            CDSAudioPlayer::PlayAndRelease(delayedQuip, false);
        } else if (hitQuip == sound) {
            hitQuip = NULL;
        } else if (delayedQuip == sound) {
            delayedQuip = NULL;
            if (lastAttacker != GameSlot::None) {
                gaming->SendScriptEvent(lastAttacker, GameEvent::HitQuip, 0, 0);
                lastAttacker = GameSlot::None;
            }
        }
        return;
    }
    case GameEvent::HitQuip:
        if (IsVisible() && !hitQuip) {
            hitQuip = CDSAudioBank::TriggerBankSample(CDSAudioPlayer::EffectsChannel, NULL, GetHitQuipSlot(),
                _Globals::ComputeSpatialPan(&bounds), this, true);
            CDSAudioPlayer::PlayAndRelease(hitQuip, false);
        }
        return;
    case GameEvent::StartBonus:
        switch (static_cast<uchar>(first >> 8)) {
        case GameBonus::Invisibility:
            if (static_cast<uchar>(first) == slot) {
                invisible = true;
                gaming->RetestTraceAreasForEntity(this);
                Invalidate(NULL, false);
            }
            break;
        case GameBonus::Invulnerability:
            if (static_cast<uchar>(first) == slot)
                invulnerable = true;
            break;
        case GameBonus::UnlimitedAmmo:
            if (static_cast<uchar>(first) == slot)
                unlimitedAmmo = true;
            break;
        }
        return;
    case GameEvent::EndBonus:
        switch (static_cast<uchar>(first >> 8)) {
        case GameBonus::Invisibility:
            if (static_cast<uchar>(first) == slot) {
                invisible = false;
                gaming->RetestTraceAreasForEntity(this);
                Invalidate(NULL, false);
            }
            break;
        case GameBonus::Invulnerability:
            if (static_cast<uchar>(first) == slot)
                invulnerable = false;
            break;
        case GameBonus::UnlimitedAmmo:
            if (static_cast<uchar>(first) == slot)
                unlimitedAmmo = false;
            break;
        }
        return;
    case GameEvent::EnterZone: {
        if (!zones[GameDirection::Left])
            return;
        ushort flags = viewFlags;
        if ((flags & Visible) && !trackedZone && (flags & Attached)) {
            trackedZone = reinterpret_cast<DangerZoneNode*>(first);
            if (CheckSlotMaskCollisions(trackedZone->state & PlayerMask, trackedZone->id) &&
                    SetFacingTrack(trackedZone->id, false)) {
                if (IsSpecialSlot())
                    Scheduler_RegisterEventSlot(FireTimer, static_cast<uint>(ScaledDelayMs(200)), EventSlot::TrackTime);
                else
                    Scheduler_RegisterEventSlot(FireTimer, _Globals::RandomRange(0, 3) * 500, EventSlot::TrackTime);
            }
        }
        return;
    }
    case GameEvent::LeaveZone:
        if (trackedZone) {
            Scheduler_FreeSlotIfLive(FireTimer);
            trackedZone = NULL;
        }
        return;
    case GameEvent::BotBlocked:
        TryBotRandomAction();
        return;
    default:
        CGameView::OnEvent(message, first, second);
    }
}

void CBulanek::ApplyPickup(uchar kind, uchar itemSlot) {
    if (itemSlot != GameSlot::None) {
        CGameView* item = gaming->CGaming_GetObjectAtSlotSafe(itemSlot);
        if (item) {
            if (kind == CWeapon::FromPickup)
                kind = item->GetPickupKind();
            gaming->UnregisterAndRemoveObject(item);
            item->ReleaseObject();
        }
    }
    if (IsLocalPlayer()) {
        if (kind == CWeapon::Shotgun)
            game->SendSpecialPickup(slot);
        else
            game->SendPickup(slot, kind, itemSlot);
    }
    if (kind == CWeapon::Mine) {
        uchar limit = game->GetMaxAmmoForKind(CWeapon::Mine);
        uchar count = ammo[CWeapon::Mine] + 1;
        ammo[CWeapon::Mine] = count > limit ? limit : count;
    } else {
        ammo[kind] = game->GetMaxAmmoForKind(kind);
    }
    if (IsLocalPlayer())
        EquipWeapon(kind);
    if (kind == CWeapon::Shotgun && gaming->weaponCount == CGaming::BasicWeaponCount)
        holdsSpecialPickup = true;
    PlayPickupSound(kind, &bounds);
}

void CGaming::CGaming_SetEntityRegisterMode(uchar mode) {
    registerMode = mode;
}

CDSObject* CLevelScript::GetOwner() {
    return this;
}

void CLevelScript::OnTimer(uint index) {
    CallExport(LevelEvent::Timer, 1, reinterpret_cast<int*>(&index));
}

CLevelScript::CLevelScript() : gaming(NULL), game(NULL) {
    CDSScript_InstallOpcodeTable(FirstCustomOpcode, levelOpcodes,
                                 sizeof(levelOpcodes) / sizeof(*levelOpcodes));
}

ClassRegEntry* CLevelScript::GetObjectClassTable() {
    return &levelScriptClass;
}

void CLevelScript::ReleaseObject() {
    ReleaseRef();
}

int CLevelScript::OpSetActive(CDSScript* script) {
    CGameView* view = reinterpret_cast<CGameView*>(script->ReadSubExpr());
    view->active = script->ReadSubExpr() > 0;
    return reinterpret_cast<int>(view);
}

int CLevelScript::OpSetInsertMode(CDSScript* script) {
    uchar mode = static_cast<uchar>(script->ReadSubExpr());
    static_cast<CLevelScript*>(script)->gaming->CGaming_SetEntityRegisterMode(mode);
    return mode;
}

int CLevelScript::OpShowView(CDSScript* script) {
    CDSView* view = reinterpret_cast<CDSView*>(script->ReadSubExpr());
    if (view)
        view->Show();
    return reinterpret_cast<int>(view);
}

int CLevelScript::OpHideView(CDSScript* script) {
    CDSView* view = reinterpret_cast<CDSView*>(script->ReadSubExpr());
    if (view)
        view->Hide();
    return reinterpret_cast<int>(view);
}

int CLevelScript::OpGetSlot(CDSScript* script) {
    int slot = script->ReadSubExpr();
    CGaming* arena = static_cast<CLevelScript*>(script)->gaming;
    return reinterpret_cast<int>(arena->CGaming_GetObjectAtSlotSafe(static_cast<uchar>(slot)));
}

int CLevelScript::OpSetAnim(CDSScript* script) {
    CAnim* animation = reinterpret_cast<CAnim*>(script->ReadSubExpr());
    int track = script->ReadSubExpr();
    int flags = script->ReadSubExpr();
    animation->SetTrack(track, flags, NULL);
    return reinterpret_cast<int>(animation);
}

int CLevelScript::OpPauseAnim(CDSScript* script) {
    CAnim* animation = reinterpret_cast<CAnim*>(script->ReadSubExpr());
    animation->PauseIfPlaying();
    return reinterpret_cast<int>(animation);
}

int CLevelScript::OpSetAnimStopFrame(CDSScript* script) {
    CAnim* animation = reinterpret_cast<CAnim*>(script->ReadSubExpr());
    animation->SetStopFrame(script->ReadSubExpr());
    return reinterpret_cast<int>(animation);
}

int CLevelScript::OpRegisterTimer(CDSScript* script) {
    uint index = script->ReadSubExpr();
    uint delayMs = script->ReadSubExpr();
    uint flags = script->ReadSubExpr();
    return static_cast<CLevelScript*>(script)->Scheduler_RegisterEventSlot(index, delayMs, flags)->index;
}

int CLevelScript::OpResumeTimer(CDSScript* script) {
    int index = script->ReadSubExpr();
    static_cast<CLevelScript*>(script)->Scheduler_ResumeSlot(index, EventSlot::Now);
    return index;
}

int CLevelScript::OpSuspendTimer(CDSScript* script) {
    int index = script->ReadSubExpr();
    static_cast<CLevelScript*>(script)->Scheduler_SuspendSlot(index);
    return index;
}

int CLevelScript::OpReleaseTimer(CDSScript* script) {
    int index = script->ReadSubExpr();
    static_cast<CLevelScript*>(script)->Scheduler_FreeSlotIfLive(index);
    return 0;
}

int CLevelScript::OpSetTimerDelay(CDSScript* script) {
    int index = script->ReadSubExpr();
    uint delayMs = script->ReadSubExpr();
    static_cast<CLevelScript*>(script)->Scheduler_SetEventDelayMs(index, delayMs);
    return index;
}

int CLevelScript::CLevelScriptOpExt_IsServer(CDSScript* script) {
    return !static_cast<CLevelScript*>(script)->game->FirstLocalPlayer();
}

int CLevelScript::OpStrmSend(CDSScript* script) {
    IDSStream* stream = reinterpret_cast<IDSStream*>(script->ReadSubExpr());
    static_cast<CLevelScript*>(script)->game->SendCustomScriptPayload(stream);
    return reinterpret_cast<int>(stream);
}

int CLevelScript::OpSetCommStream(CDSScript* script) {
    IDSStream* stream = reinterpret_cast<IDSStream*>(script->ReadSubExpr());
    static_cast<CLevelScript*>(script)->game->SetCommStream(stream);
    return reinterpret_cast<int>(stream);
}

int CLevelScript::CLevelScriptOpExt_IsNet(CDSScript* script) {
    const CGame* game = static_cast<CLevelScript*>(script)->game;
    if (game->HasNetwork())
        return game->FirstLocalPlayer() ? 2 : 1;
    return 0;
}

int CLevelScript::OpPlayAnim(CDSScript* script) {
    CAnim* animation = reinterpret_cast<CAnim*>(script->ReadSubExpr());
    int repeat = script->ReadSubExpr();
    if (animation)
        animation->SetTimelineActive(repeat != 0);
    return reinterpret_cast<int>(animation);
}

int CLevelScript::OpSeekAnim(CDSScript* script) {
    CAnim* anim = reinterpret_cast<CAnim*>(script->ReadSubExpr());
    int frame = script->ReadSubExpr();
    if (anim && anim->GetObjectClassTable()->Contains(&animClass)) {
        anim->player.SeekToFrame(frame);
        return reinterpret_cast<int>(anim);
    }
    return 0;
}

int CLevelScript::OpCollectionResize(CDSScript* script) {
    CLevelScript* level = static_cast<CLevelScript*>(script);
    CDSCollection* collection = reinterpret_cast<CDSCollection*>(level->ReadSubExpr());
    int size = level->ReadSubExpr();
    bool release = level->ReadSubExpr() != 0;
    if (collection)
        collection->CDSCollection_Resize(size, release);
    return reinterpret_cast<int>(collection);
}

int CLevelScript::OpCollectionRemove(CDSScript* script) {
    CLevelScript* level = static_cast<CLevelScript*>(script);
    CDSCollection* collection = reinterpret_cast<CDSCollection*>(level->ReadSubExpr());
    int index = level->ReadSubExpr();
    int count = level->ReadSubExpr();
    bool release = level->ReadSubExpr() != 0;
    if (!collection)
        return 0;
    collection->Remove(index, count, release);
    return reinterpret_cast<int>(collection);
}

int CLevelScript::OpFreeObject(CDSScript* script) {
    CDSObject* object = reinterpret_cast<CDSObject*>(script->ReadSubExpr());
    if (object)
        object->ReleaseObject();
    return 0;
}

int CLevelScript::OpEnableFireThrough(CDSScript* script) {
    CGameView* view = reinterpret_cast<CGameView*>(script->ReadSubExpr());
    view->fireThrough = script->ReadSubExpr() != 0;
    return reinterpret_cast<int>(view);
}

int CLevelScript::OpBindToSlot(CDSScript* script) {
    CGameView* view = reinterpret_cast<CGameView*>(script->ReadSubExpr());
    int slot = script->ReadSubExpr();
    static_cast<CLevelScript*>(script)->gaming->RegisterObjectAtSlot(view, static_cast<uchar>(slot));
    return reinterpret_cast<int>(view);
}

int CLevelScript::OpSetObstacleBounds(CDSScript* script) {
    CGameView* view = reinterpret_cast<CGameView*>(script->ReadSubExpr());
    ViewRect bounds;
    bounds.topLeft.x = script->ReadSubExpr();
    bounds.topLeft.y = script->ReadSubExpr();
    bounds.bottomRight.x = script->ReadSubExpr();
    bounds.bottomRight.y = script->ReadSubExpr();
    view->collision = bounds;
    view->active = true;
    return reinterpret_cast<int>(view);
}

int CLevelScript::OpCreateObstacle(CDSScript* script) {
    CLevelScript* level = static_cast<CLevelScript*>(script);
    RECT rect;
    rect.left = level->ReadSubExpr();
    rect.top = level->ReadSubExpr();
    rect.right = level->ReadSubExpr();
    rect.bottom = level->ReadSubExpr();
    return reinterpret_cast<int>(new CObstacle(rect));
}

int CLevelScript::OpResortDepth(CDSScript* script) {
    CGameView* view = reinterpret_cast<CGameView*>(script->ReadSubExpr());
    if (view)
        static_cast<CLevelScript*>(script)->gaming->InsertEntityByDepth(view);
    return reinterpret_cast<int>(view);
}

int CLevelScript::OpTranslateTo(CDSScript* script) {
    CDSView* view = reinterpret_cast<CDSView*>(script->ReadSubExpr());
    int x = script->ReadSubExpr();
    int y = script->ReadSubExpr();
    if (view)
        view->SetPosition(x, y);
    return reinterpret_cast<int>(view);
}

int CLevelScript::OpEvalSeq3(CDSScript* script) {
    int first = script->ReadSubExpr();
    script->ReadSubExpr();
    script->ReadSubExpr();
    return first;
}

int CLevelScript::OpPlaySlotSound(CDSScript* script) {
    int sound = script->ReadSubExpr();
    uchar slot = static_cast<uchar>(script->ReadSubExpr());
    static_cast<CLevelScript*>(script)->gaming->TriggerLevelScriptSound(slot, sound);
    return 0;
}

int CLevelScript::OpSetOpacity(CDSScript* script) {
    CBitmap* bitmap = reinterpret_cast<CBitmap*>(script->ReadSubExpr());
    int opacity = script->ReadSubExpr();
    if (bitmap)
        bitmap->GetImage()->opacity = static_cast<uchar>(opacity);
    return reinterpret_cast<int>(bitmap);
}

int CLevelScript::OpSetTimerData(CDSScript* script) {
    int index = script->ReadSubExpr();
    int data = script->ReadSubExpr();
    static_cast<CLevelScript*>(script)->Scheduler_GetEventSlot(index)->userData = data;
    return index;
}

int CLevelScript::OpGetTimerData(CDSScript* script) {
    uint index = script->ReadSubExpr();
    return static_cast<CLevelScript*>(script)->Scheduler_GetEventSlot(index)->userData;
}

int CLevelScript::OpIsAnimationPlaying(CDSScript* script) {
    CGameView* view = reinterpret_cast<CGameView*>(script->ReadSubExpr());
    if (!view || !view->GetObjectClassTable()->Contains(&animClass))
        return 0;
    CDSVideoPlayer& player = static_cast<CAnim*>(view)->player;
    EventSlot* slot = player.Scheduler_GetEventSlot(CDSVideoPlayer::FrameTimer);
    return (slot->flags & EventSlot::Suspended) != EventSlot::Suspended;
}

int CLevelScript::OpNewCollection(CDSScript*) {
    return reinterpret_cast<int>(new CDSCollection);
}

int CLevelScript::OpCollectionCount(CDSScript* script) {
    CDSCollection* collection = reinterpret_cast<CDSCollection*>(script->ReadSubExpr());
    if (!collection)
        return 0;
    return collection->count;
}

int CLevelScript::OpCollectionGet(CDSScript* script) {
    CDSCollection* collection = reinterpret_cast<CDSCollection*>(script->ReadSubExpr());
    int index = script->ReadSubExpr();
    if (!collection)
        return 0;
    return reinterpret_cast<int>(collection->items[index]);
}

int CLevelScript::OpArraySet(CDSScript* script) {
    CDSCollection* collection = reinterpret_cast<CDSCollection*>(script->ReadSubExpr());
    int index = script->ReadSubExpr();
    void* item = reinterpret_cast<void*>(script->ReadSubExpr());
    if (!collection)
        return 0;
    collection->items[index] = item;
    return reinterpret_cast<int>(collection);
}

int CLevelScript::OpCollectionInsert(CDSScript* script) {
    CDSCollection* collection = reinterpret_cast<CDSCollection*>(script->ReadSubExpr());
    int index = script->ReadSubExpr();
    void* item = reinterpret_cast<void*>(script->ReadSubExpr());
    if (!collection)
        return 0;
    if (index < 0)
        index = collection->count;
    collection->Insert(item, index);
    return reinterpret_cast<int>(collection);
}

int CLevelScript::OpGetResource(CDSScript* script) {
    try {
        CBulanci* app = static_cast<CBulanci*>(dsApp);
        return reinterpret_cast<int>(app->game.GetResource(script->ReadI32()));
    } catch (CDSException*) {
        return 0;
    }
}

int CLevelScript::OpSetDepthOffset(CDSScript* script) {
    CGameView* view = reinterpret_cast<CGameView*>(script->ReadSubExpr());
    view->SetDepthOffset(script->ReadSubExpr());
    return reinterpret_cast<int>(view);
}

int CLevelScript::OpInsertView(CDSScript* script) {
    CGameView* view = reinterpret_cast<CGameView*>(script->ReadSubExpr());
    static_cast<CLevelScript*>(script)->gaming->CGaming_AddEntity(view, GameLayer::Current);
    return reinterpret_cast<int>(view);
}

int CLevelScript::OpRemoveView(CDSScript* script) {
    CGameView* view = reinterpret_cast<CGameView*>(script->ReadSubExpr());
    static_cast<CLevelScript*>(script)->gaming->UnregisterAndRemoveObject(view);
    if (script->ReadSubExpr() && view) {
        view->ReleaseObject();
        return 0;
    }
    return reinterpret_cast<int>(view);
}

int CLevelScript::OpSetMusic(CDSScript* script) {
    uint music = script->ReadI32();
    uint soundBank = script->ReadI32();
    static_cast<CLevelScript*>(script)->gaming->SetMusicAndSoundBank(music, soundBank);
    return 0;
}

int CLevelScript::OpDefineDangerZone(CDSScript* script) {
    CDSRect area(0, 0, 0, 0);
    uint id = ReadZone(&area, script);
    static_cast<CLevelScript*>(script)->gaming->AppendDangerZoneNode(id, &area, DangerZoneNode::Script, NULL);
    return 0;
}

int CLevelScript::OpDefineTraceArea(CDSScript* script) {
    CDSRect area(0, 0, 0, 0);
    uint id = ReadZone(&area, script);
    uint flags = script->ReadSubExpr() | DangerZoneNode::Script;
    static_cast<CLevelScript*>(script)->gaming->AppendDangerZoneNode(id, &area, flags, NULL);
    return 0;
}

int CLevelScript::OpCreateBitmap(CDSScript* script) {
    CLevelScript* level = static_cast<CLevelScript*>(script);
    int x = level->ReadSubExpr();
    int y = level->ReadSubExpr();
    CBulanci* app = static_cast<CBulanci*>(dsApp);
    CDSObject* resource = app->game.GetResource(level->ReadI32());
    CDSImage::RasterRef image(resource);
    return reinterpret_cast<int>(new CBitmap(x, y, image));
}

int CLevelScript::OpLoadPreface(CDSScript* script) {
    CBulanci* app = static_cast<CBulanci*>(dsApp);
    CDSObject* resource = app->game.GetResource(script->ReadI32());
    CDSImage::RasterRef image(resource);
    CGaming* gaming = static_cast<CLevelScript*>(script)->gaming;
    image.TransferTo(gaming->preface);
    return 0;
}

int CLevelScript::OpSetViewImage(CDSScript* script) {
    CLevelScript* level = static_cast<CLevelScript*>(script);
    CBitmap* view = reinterpret_cast<CBitmap*>(level->ReadSubExpr());
    uint resourceId = level->ReadI32();
    if (view) {
        CDSImage::Raster* destination = view->GetImage();
        CBulanci* app = static_cast<CBulanci*>(dsApp);
        CDSObject* resource = app->game.GetResource(resourceId);
        CDSImage::RasterRef source(resource);
        destination->CopyMaskPlane(static_cast<uchar*>(source->GetColorPlane()));
    }
    return reinterpret_cast<int>(view);
}

int CLevelScript::OpCreateMine(CDSScript* script) {
    CLevelScript* level = static_cast<CLevelScript*>(script);
    int x = level->ReadSubExpr();
    int y = level->ReadSubExpr();
    return reinterpret_cast<int>(new CMina(level->gaming, x, y));
}

int CLevelScript::OpKillObject(CDSScript* script) {
    uchar slot = static_cast<uchar>(script->ReadSubExpr());
    CGameView* view = static_cast<CLevelScript*>(script)->gaming->CGaming_GetObjectAtSlotSafe(slot);
    if (!view || view->GetObjectClassTable()->id != CBulanek::ClassId)
        return 0;
    return static_cast<CBulanek*>(view)->TeleportTo(-1, -1, false);
}

int CLevelScript::OpTeleportPlayerTo(CDSScript* script) {
    uchar slot = static_cast<uchar>(script->ReadSubExpr());
    int x = script->ReadSubExpr();
    int y = script->ReadSubExpr();
    bool force = script->ReadSubExpr() != 0;
    CGameView* view = static_cast<CLevelScript*>(script)->gaming->CGaming_GetObjectAtSlotSafe(slot);
    if (view && view->GetObjectClassTable()->id == CBulanek::ClassId)
        return static_cast<CBulanek*>(view)->TeleportTo(x, y, force);
    return 0;
}

int CLevelScript::OpFireShot(CDSScript* script) {
    CLevelScript* level = static_cast<CLevelScript*>(script);
    CGaming::ShotOrigin position;
    position.x = script->ReadSubExpr();
    position.y = script->ReadSubExpr();
    uchar direction = static_cast<uchar>(script->ReadSubExpr());
    uchar slot = static_cast<uchar>(script->ReadSubExpr());
    uchar flags = static_cast<uchar>(script->ReadSubExpr());
    const RECT* source = slot < GameSlot::None
        ? &level->gaming->CGaming_GetObjectAtSlotSafe(slot)->GetBounds() : NULL;
    level->gaming->SpawnBulletAndPlaySound(position, direction, slot, flags, source, NULL);
    return 0;
}

int CLevelScript::OpFireShotEx(CDSScript* script) {
    CLevelScript* level = static_cast<CLevelScript*>(script);
    CGaming::ShotOrigin position;
    position.x = script->ReadSubExpr();
    position.y = script->ReadSubExpr();
    uchar direction = static_cast<uchar>(script->ReadSubExpr());
    uchar slot = static_cast<uchar>(script->ReadSubExpr());
    uchar flags = static_cast<uchar>(script->ReadSubExpr());
    const CGaming::BulletFrameSet* frames = reinterpret_cast<const CGaming::BulletFrameSet*>(script->ReadSubExpr());
    const RECT* source = slot < GameSlot::None
        ? &level->gaming->CGaming_GetObjectAtSlotSafe(slot)->GetBounds() : NULL;
    level->gaming->SpawnBulletAndPlaySound(position, direction, slot, flags, source, frames);
    return 0;
}

int CLevelScript::OpInsertOpponent(CDSScript* script) {
    int color = script->ReadSubExpr();
    int hits = script->ReadSubExpr();
    int speed = script->ReadSubExpr();
    int weapon = script->ReadSubExpr();
    static_cast<CLevelScript*>(script)->gaming->InsertOpponent(color, hits, speed, weapon);
    return 0;
}

int CLevelScript::OpInsertPlayers(CDSScript* script) {
    static_cast<CLevelScript*>(script)->gaming->InsertPlayers();
    return 0;
}

int CLevelScript::OpInsertVampires(CDSScript* script) {
    static_cast<CLevelScript*>(script)->gaming->InsertVampires();
    return 0;
}

void* __cdecl CLevelScript::CreateObject() {
    return new CLevelScript;
}

void CLevelScript::Bind(CGaming* gaming, CGame* game) {
    this->gaming = gaming;
    this->game = game;
}

uint CLevelScript::ReadZone(CDSRect* area, CDSScript* script) {
    uint id = script->ReadSubExpr();
    area->left = script->ReadSubExpr();
    area->top = script->ReadSubExpr();
    area->right = script->ReadSubExpr();
    area->bottom = script->ReadSubExpr();
    return id;
}

int CLevelScript::OpCreateAnim(CDSScript* script) {
    CLevelScript* level = static_cast<CLevelScript*>(script);
    int x = level->ReadSubExpr();
    int y = level->ReadSubExpr();
    uchar flags = level->ReadU8();
    CAnim* anim = new CAnim(x, y, NULL, 0);
    uchar count = level->ReadU8();
    while (count) {
        --count;
        CBulanci* app = static_cast<CBulanci*>(dsApp);
        CDSObject* resource = app->game.GetResource(level->ReadI32());
        CDSStreamReference<IDSVideoSource> sequence(resource, videoSourceInterface);
        anim->BindSequence(sequence);
    }
    anim->SetTrack(0, flags, NULL);
    return reinterpret_cast<int>(anim);
}

void CGaming::DestroyObjectAtSlot(uchar slot) {
    if (slot != GameSlot::None) {
        CGameView* entity = CGaming_GetObjectAtSlotSafe(slot);
        if (entity) {
            UnregisterAndRemoveObject(entity);
            entity->ReleaseObject();
        }
    }
}

void CGaming::PlaceWorldPickup(uchar kind, uchar slot, const CDSImage::Point& position) {
    DestroyObjectAtSlot(slot);
    CGameView* pickup = CreatePickup(kind, slot);
    pickup->SetPosition(position.x, position.y);
    CGaming_AddEntity(pickup, GameLayer::ByDepth);
}

void CGaming::PlaceSpecialPickup(const CDSImage::Point& position) {
    PlaceWorldPickup(CWeapon::Shotgun, GameSlot::Pickup, position);
}

CGameView* CGaming::CreatePickup(uchar kind, uchar slot) {
    CAnim* animation;
    CreateAnimation(&animation, pickupAnimationIds[kind], false);
    CGameView* pickup = animation;
    pickup->userData = reinterpret_cast<void*>(kind);
    RegisterObjectAtSlot(pickup, slot);
    return pickup;
}

void CGaming::SpawnPickupAndBroadcast(uchar kind) {
    uchar slot = GameSlot::Pickup;
    if (kind != CWeapon::Shotgun) {
        for (slot = GameSlot::Pickup + 1; slot < GameSlot::Pickup + GameSlot::PickupCount; ++slot) {
            if (!CGaming_GetObjectAtSlotSafe(slot))
                goto available;
        }
        return;
    }

available:
    CGameView* pickup = CreatePickup(kind, slot);
    RegisterEntity(pickup);
    if (kind == CWeapon::Shotgun)
        game->SendSpecialPickupSpawn(&pickup->GetBounds());
    else
        game->SendPickupSpawn(kind, slot, &pickup->GetBounds());
}

void CGaming::SpawnRandomPickup() {
    if (!game->FirstLocalPlayer()) {
        enum { PickupWeight = 25 };
        int count = weaponCount;
        uchar kind = static_cast<uchar>(rand() * (count * PickupWeight - PickupWeight)
            / (RAND_MAX + 1) / PickupWeight + CWeapon::Shotgun);
        if (kind >= CWeapon::Detonator)
            ++kind;
        if (kind == CWeapon::Shotgun && CGaming_GetObjectAtSlotSafe(GameSlot::Pickup))
            kind = CWeapon::MachineGun;
        if (kind < weaponCount)
            SpawnPickupAndBroadcast(kind);
    }
}

void CLevelScript::QueueActiveTimers(CDynPtrArray* queue) {
    uint count = BeginTimerScan();
    while (count) {
        EventSlot* slot = Scheduler_GetEventSlot(--count);
        if (slot && !slot->IsSuspended())
            PauseEntry::Append(queue, PauseEntry::Timer, slot);
    }
}
