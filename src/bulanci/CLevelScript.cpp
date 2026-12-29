#include "CLevelScript.h"

// !PROLOGUE BEGIN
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

static const uint pickupAnimationIds[] = {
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

// !PROLOGUE END

// !FUNC 0x0047b410 BEGIN
ClassRegEntry levelScriptClass(CLevelScript::ClassId, &scriptClass, CLevelScript::CreateObject);
// !FUNC 0x0047b410 END

// !FUNC 0x0047b440 BEGIN
CDSInterfaceLink levelScriptReferenced(&levelScriptClass, &referencedInterface,
    CastClassInterface<CLevelScript, IDSReferenced>);
// !FUNC 0x0047b440 END

// !FUNC 0x0047b470 BEGIN
CDSInterfaceLink levelScriptResource(&levelScriptClass, &resourceInterface,
    CastClassInterface<CLevelScript, IDSResource>);
// !FUNC 0x0047b470 END

// !FUNC 0x0047b4a0 BEGIN
CDSInterfaceLink levelScriptUpdated(&levelScriptClass, &updatedInterface,
    CastClassInterface<CLevelScript, IDSUpdated>);
// !FUNC 0x0047b4a0 END

// !FUNC 0x0041f5d0 BEGIN
/* 41F5D0-41F60B 0003B */
void CGaming::InsertOpponent(int color, int hits, int speed, int weapon) {
    int count = CountScriptOpponents();
    if (count < GameSlot::PlayerCount) {
        CGaming_SetEntityRegisterMode(1);
        SpawnPlayer(static_cast<uchar>(GameSlot::Opponent + count), color, hits, speed, weapon);
    }
}
// !FUNC 0x0041f5d0 END

// !FUNC 0x00416810 BEGIN
/* 416810-41682A 0001A */
CGameView* CGaming::CGaming_GetObjectAtSlotSafe(uchar slot) {
    return slot < GameSlot::Count ? objects[slot] : 0;
}
// !FUNC 0x00416810 END

// !FUNC 0x00420b30 BEGIN
/* 420B30-420D3C 0020C */
// Q14: as for ApplyPickup, the original caller reloads ECX after IsSpecialSlot.
// src: reasoned from the six slots registered by the player and its event handler.
void CBulanek::OnTimer(uint index) {
    switch (index) {
    case 0:
        if (++reloadProgress == 16) {
            Scheduler_SuspendSlot(0);
            if (IsLocalPlayer()) {
                CBulanek_ResetAmmoAndPlayReload();
                game->SendReload(slot);
            }
        } else if (weapon->kind == 0) {
            RefreshHudWeaponStrip();
        }
        break;
    case 1:
        TriggerPrimaryActionAndBroadcast();
        break;
    case 2: {
        CWeapon* current = weapon;
        if (current->player.Scheduler_GetEventSlot(0)->flags & EventSlot::Suspended)
            TeleportTo(-1, -1, false);
        break;
    }
    case 3: {
        CWeapon* current = weapon;
        if ((current->player.Scheduler_GetEventSlot(0)->flags & EventSlot::Suspended) && IsSpecialSlot()) {
            TryBotRandomAction();
            ArmSpecialSlotTimers();
        }
        break;
    }
    case 4:
        if (zones[0]) {
            for (int i = 0; i < 4; ++i) {
                if ((zones[i]->state & 15) && CheckSlotMaskCollisions(zones[i]->state & 15, zones[i]->id)) {
                    if (SetFacingTrack(zones[i]->id, false))
                        Scheduler_RegisterEventSlot(1, static_cast<uint>(1.0 / (speed / 100.0) * 200.0), EventSlot::TrackTime);
                    break;
                }
            }
        }
        break;
    case 5:
        opacity += 10;
        if (opacity > 100) {
            opacity = 100;
            Scheduler_SuspendSlot(5);
        }
        Invalidate(0, false);
        break;
    }
}
// !FUNC 0x00420b30 END

// !FUNC 0x00420d40 BEGIN
/* 420D40-4212A4 00564 */
// Q14: the timer and event handlers share calls to the external player methods.
// src: reasoned from the arena messages and the tables following 421185.
void CBulanek::OnEvent(ushort message, uint first, uint second) {
    switch (message) {
    case 0xd7:
        if (IsVisible() && !invulnerable) {
            bool killed = !IsSpecialSlot() || --hitsRemaining == 0;
            if (killed)
                OnDeath(static_cast<uchar>(first >> 8), static_cast<uchar>(first));
            else
                *reinterpret_cast<uint*>(second) = 0;
        } else {
            *reinterpret_cast<uint*>(second) = 0;
        }
        return;
    case 0xd8: {
        uchar victim = static_cast<uchar>(first);
        if (gaming->IsPlayerSlotOccupied(victim)) {
            ++score;
            if (victim < 4)
                ++scoreBySlot[victim];
            gaming->UpdateScoreHud(this);
        }
        return;
    }
    case 0xd9:
        SyncWeaponFromSpawner();
        return;
    case 1: {
        CDSAudioPlayer* sound = reinterpret_cast<CDSAudioPlayer*>(first);
        if (deathSound == sound) {
            deathSound = NULL;
            delayedQuip = CDSAudioBank::TriggerBankSample(1, NULL, GetDelayedQuipSlot(),
                _Globals::ComputeSpatialPan(&bounds), this, true);
            CDSAudioPlayer::PlayAndRelease(delayedQuip, false);
        } else if (hitQuip == sound) {
            hitQuip = NULL;
        } else if (delayedQuip == sound) {
            delayedQuip = NULL;
            if (lastAttacker != 0xff) {
                gaming->SendScriptEvent(lastAttacker, 0xdb, 0, 0);
                lastAttacker = 0xff;
            }
        }
        return;
    }
    case 0xdb:
        if (IsVisible() && !hitQuip) {
            hitQuip = CDSAudioBank::TriggerBankSample(1, NULL, GetHitQuipSlot(),
                _Globals::ComputeSpatialPan(&bounds), this, true);
            CDSAudioPlayer::PlayAndRelease(hitQuip, false);
        }
        return;
    case 0xee:
        switch (static_cast<uchar>(first >> 8)) {
        case 0:
            if (static_cast<uchar>(first) == slot) {
                invisible = true;
                gaming->RetestTraceAreasForEntity(this);
                Invalidate(NULL, false);
            }
            break;
        case 1:
            if (static_cast<uchar>(first) == slot)
                invulnerable = true;
            break;
        case 2:
            if (static_cast<uchar>(first) == slot)
                unlimitedAmmo = true;
            break;
        }
        return;
    case 0xef:
        switch (static_cast<uchar>(first >> 8)) {
        case 0:
            if (static_cast<uchar>(first) == slot) {
                invisible = false;
                gaming->RetestTraceAreasForEntity(this);
                Invalidate(NULL, false);
            }
            break;
        case 1:
            if (static_cast<uchar>(first) == slot)
                invulnerable = false;
            break;
        case 2:
            if (static_cast<uchar>(first) == slot)
                unlimitedAmmo = false;
            break;
        }
        return;
    case 0xf2: {
        if (!zones[0])
            return;
        ushort flags = viewFlags;
        if ((flags & Visible) && !trackedZone && (flags & Attached)) {
            trackedZone = reinterpret_cast<DangerZoneNode*>(first);
            if (CheckSlotMaskCollisions(trackedZone->state & 15, trackedZone->id) &&
                    SetFacingTrack(trackedZone->id, false)) {
                if (IsSpecialSlot())
                    Scheduler_RegisterEventSlot(1, static_cast<uint>(1.0 / (speed / 100.0) * 200.0), EventSlot::TrackTime);
                else
                    Scheduler_RegisterEventSlot(1, _Globals::RandomRange(0, 3) * 500, EventSlot::TrackTime);
            }
        }
        return;
    }
    case 0xf3:
        if (trackedZone) {
            Scheduler_FreeSlotIfLive(1);
            trackedZone = NULL;
        }
        return;
    case 0x102:
        TryBotRandomAction();
        return;
    default:
        CGameView::OnEvent(message, first, second);
    }
}
// !FUNC 0x00420d40 END

// !FUNC 0x0041eba0 BEGIN
/* 41EBA0-41ECA0 00100 */
// Q14: 41EBB5 keeps the arena after the same-unit slot lookup at 416810.
// src: reasoned from item removal at 41EBCF and the two pickup broadcasts.
void CBulanek::ApplyPickup(uchar kind, uchar itemSlot) {
    if (itemSlot != 0xff) {
        CGameView* item = gaming->CGaming_GetObjectAtSlotSafe(itemSlot);
        if (item) {
            if (kind == 0xff)
                kind = item->GetPickupKind();
            gaming->UnregisterAndRemoveObject(item);
            item->ReleaseObject();
        }
    }
    if (IsLocalPlayer()) {
        if (kind == 1)
            game->SendSpecialPickup(slot);
        else
            game->SendPickup(slot, kind, itemSlot);
    }
    if (kind == 2) {
        uchar limit = game->GetMaxAmmoForKind(2);
        uchar count = ammo[2] + 1;
        ammo[2] = count > limit ? limit : count;
    } else {
        ammo[kind] = game->GetMaxAmmoForKind(kind);
    }
    if (IsLocalPlayer())
        EquipWeapon(kind);
    if (kind == 1 && gaming->weaponCount == 2)
        holdsSpecialPickup = true;
    PlayPickupSound(kind, &bounds);
}
// !FUNC 0x0041eba0 END

// !FUNC 0x004168c0 BEGIN
/* 4168C0-4168CD 0000D */
void CGaming::CGaming_SetEntityRegisterMode(uchar mode) {
    registerMode = mode;
}
// !FUNC 0x004168c0 END

CDSObject* CLevelScript::GetOwner() {
    return reinterpret_cast<CDSObject*>(this);
}

// !FUNC 0x00416a90 BEGIN
/* 416A90-416AA7 00017 */
void CLevelScript::OnTimer(uint index) {
    CallExport(LevelEvent::Timer, 1, reinterpret_cast<int*>(&index));
}
// !FUNC 0x00416a90 END

// !FUNC 0x004185c0 BEGIN
/* 4185C0-418674 000B4 */
CLevelScript::CLevelScript() : gaming(0), game(0) {
    CDSScript_InstallOpcodeTable(FirstCustomOpcode, levelOpcodes,
                                 sizeof(levelOpcodes) / sizeof(*levelOpcodes));
}
// !FUNC 0x004185c0 END

// !FUNC 0x00418680 BEGIN
/* 418680-418686 00006 */
ClassRegEntry* CLevelScript::GetObjectClassTable() {
    return &levelScriptClass;
}
// !FUNC 0x00418680 END

// !FUNC 0x00418690 BEGIN
// Generated by the virtual destructor.
// !FUNC 0x00418690 END

// !FUNC 0x004186a0 BEGIN
// Generated by the virtual destructor.
// !FUNC 0x004186a0 END

// !FUNC 0x004186b0 BEGIN
// Generated by the virtual destructor.
// !FUNC 0x004186b0 END

// !FUNC 0x004186c0 BEGIN
// Generated by the virtual GetOwner override.
// !FUNC 0x004186c0 END

// !FUNC 0x004186d0 BEGIN
// Generated by the virtual destructor.
// !FUNC 0x004186d0 END

// !FUNC 0x004186e0 BEGIN
// Generated by the virtual GetOwner override.
// !FUNC 0x004186e0 END

// !FUNC 0x004186f0 BEGIN
// Implicit virtual destructor.
// !FUNC 0x004186f0 END

// !FUNC 0x00418be0 BEGIN
// Generated by the virtual ReleaseObject override.
// !FUNC 0x00418be0 END

// !FUNC 0x00418bf0 BEGIN
// Generated by the virtual ReleaseObject override.
// !FUNC 0x00418bf0 END

// !FUNC 0x0041a450 BEGIN
// Generated by the virtual destructor.
// !FUNC 0x0041a450 END

// !FUNC 0x004216c0 BEGIN
/* 4216C0-4216EF 0002F */
void CLevelScript::ReleaseObject() {
    ReleaseRef();
}
// !FUNC 0x004216c0 END

// !FUNC 0x00421810 BEGIN
// Generated by the virtual ReleaseObject override.
// !FUNC 0x00421810 END

// !FUNC 0x00421820 BEGIN
// Generated from the ReleaseObject override.
// !FUNC 0x00421820 END

// !FUNC 0x00422770 BEGIN
// Generated by the virtual GetOwner override.
// !FUNC 0x00422770 END


// !FUNC 0x00416ab0 BEGIN
/* 416AB0-416AD3 00023 */
int CLevelScript::OpSetActive(CDSScript* script) {
    CGameView* view = reinterpret_cast<CGameView*>(script->ReadSubExpr());
    view->active = script->ReadSubExpr() > 0;
    return reinterpret_cast<int>(view);
}
// !FUNC 0x00416ab0 END

// !FUNC 0x00416ae0 BEGIN
/* 416AE0-416B07 00027 */
int CLevelScript::OpSetInsertMode(CDSScript* script) {
    uchar mode = static_cast<uchar>(script->ReadSubExpr());
    static_cast<CLevelScript*>(script)->gaming->CGaming_SetEntityRegisterMode(mode);
    return mode;
}
// !FUNC 0x00416ae0 END

// !FUNC 0x00416b10 BEGIN
/* 416B10-416B2B 0001B */
int CLevelScript::OpShowView(CDSScript* script) {
    CDSView* view = reinterpret_cast<CDSView*>(script->ReadSubExpr());
    if (view)
        view->Show();
    return reinterpret_cast<int>(view);
}
// !FUNC 0x00416b10 END

// !FUNC 0x00416b30 BEGIN
/* 416B30-416B4B 0001B */
int CLevelScript::OpHideView(CDSScript* script) {
    CDSView* view = reinterpret_cast<CDSView*>(script->ReadSubExpr());
    if (view)
        view->Hide();
    return reinterpret_cast<int>(view);
}
// !FUNC 0x00416b30 END

// !FUNC 0x00416b50 BEGIN
/* 416B50-416B6A 0001A */
int CLevelScript::OpGetSlot(CDSScript* script) {
    int slot = script->ReadSubExpr();
    return reinterpret_cast<int>(static_cast<CLevelScript*>(script)->gaming->CGaming_GetObjectAtSlotSafe(static_cast<uchar>(slot)));
}
// !FUNC 0x00416b50 END

// !FUNC 0x00416b70 BEGIN
/* 416B70-416BA5 00035 */
int CLevelScript::OpSetAnim(CDSScript* script) {
    CAnim* animation = reinterpret_cast<CAnim*>(script->ReadSubExpr());
    int track = script->ReadSubExpr();
    int flags = script->ReadSubExpr();
    animation->SetTrack(track, flags, 0);
    return reinterpret_cast<int>(animation);
}
// !FUNC 0x00416b70 END

// !FUNC 0x00416bb0 BEGIN
/* 416BB0-416BCB 0001B */
int CLevelScript::OpPauseAnim(CDSScript* script) {
    CAnim* animation = reinterpret_cast<CAnim*>(script->ReadSubExpr());
    animation->PauseIfPlaying();
    return reinterpret_cast<int>(animation);
}
// !FUNC 0x00416bb0 END

// !FUNC 0x00416bd0 BEGIN
/* 416BD0-416BF7 00027 */
int CLevelScript::OpSetAnimStopFrame(CDSScript* script) {
    CAnim* animation = reinterpret_cast<CAnim*>(script->ReadSubExpr());
    animation->SetStopFrame(script->ReadSubExpr());
    return reinterpret_cast<int>(animation);
}
// !FUNC 0x00416bd0 END

// !FUNC 0x00416c00 BEGIN
/* 416C00-416C35 00035 */
int CLevelScript::OpRegisterTimer(CDSScript* script) {
    uint index = script->ReadSubExpr();
    uint delayMs = script->ReadSubExpr();
    uint flags = script->ReadSubExpr();
    return static_cast<CLevelScript*>(script)->Scheduler_RegisterEventSlot(index, delayMs, flags)->index;
}
// !FUNC 0x00416c00 END

// !FUNC 0x00416c40 BEGIN
/* 416C40-416C62 00022 */
int CLevelScript::OpResumeTimer(CDSScript* script) {
    int index = script->ReadSubExpr();
    static_cast<CLevelScript*>(script)->Scheduler_ResumeSlot(index, -1);
    return index;
}
// !FUNC 0x00416c40 END

// !FUNC 0x00416c70 BEGIN
/* 416C70-416C90 00020 */
int CLevelScript::OpSuspendTimer(CDSScript* script) {
    int index = script->ReadSubExpr();
    static_cast<CLevelScript*>(script)->Scheduler_SuspendSlot(index);
    return index;
}
// !FUNC 0x00416c70 END

// !FUNC 0x00416c90 BEGIN
/* 416C90-416CAC 0001C */
int CLevelScript::OpReleaseTimer(CDSScript* script) {
    int index = script->ReadSubExpr();
    static_cast<CLevelScript*>(script)->Scheduler_FreeSlotIfLive(index);
    return 0;
}
// !FUNC 0x00416c90 END

// !FUNC 0x00416cb0 BEGIN
/* 416CB0-416CD8 00028 */
int CLevelScript::OpSetTimerDelay(CDSScript* script) {
    int index = script->ReadSubExpr();
    uint delayMs = script->ReadSubExpr();
    static_cast<CLevelScript*>(script)->Scheduler_SetEventDelayMs(index, delayMs);
    return index;
}
// !FUNC 0x00416cb0 END

// !FUNC 0x00416d30 BEGIN
/* 416D30-416D43 00013 */
int CLevelScript::CLevelScriptOpExt_IsServer(CDSScript* script) {
    return !static_cast<CLevelScript*>(script)->game->FirstLocalPlayer();
}
// !FUNC 0x00416d30 END

// !FUNC 0x00416d50 BEGIN
/* 416D50-416D70 00020 */
int CLevelScript::OpStrmSend(CDSScript* script) {
    IDSStream* stream = reinterpret_cast<IDSStream*>(script->ReadSubExpr());
    static_cast<CLevelScript*>(script)->game->SendCustomScriptPayload(stream);
    return reinterpret_cast<int>(stream);
}
// !FUNC 0x00416d50 END

// !FUNC 0x00416d70 BEGIN
/* 416D70-416D90 00020 */
int CLevelScript::OpSetCommStream(CDSScript* script) {
    IDSStream* stream = reinterpret_cast<IDSStream*>(script->ReadSubExpr());
    static_cast<CLevelScript*>(script)->game->SetCommStream(stream);
    return reinterpret_cast<int>(stream);
}
// !FUNC 0x00416d70 END

// !FUNC 0x00416d90 BEGIN
/* 416D90-416DB4 00024 */
int CLevelScript::CLevelScriptOpExt_IsNet(CDSScript* script) {
    const CGame* game = static_cast<CLevelScript*>(script)->game;
    if (game->HasNetwork())
        return game->FirstLocalPlayer() ? 2 : 1;
    return 0;
}
// !FUNC 0x00416d90 END

// !FUNC 0x00416dc0 BEGIN
/* 416DC0-416DF0 00030 */
int CLevelScript::OpPlayAnim(CDSScript* script) {
    CAnim* animation = reinterpret_cast<CAnim*>(script->ReadSubExpr());
    int repeat = script->ReadSubExpr();
    if (animation)
        animation->SetTimelineActive(repeat != 0);
    return reinterpret_cast<int>(animation);
}
// !FUNC 0x00416dc0 END

// !FUNC 0x00416df0 BEGIN
/* 416DF0-416E3A 0004A */
int CLevelScript::OpSeekAnim(CDSScript* script) {
    CAnim* anim = reinterpret_cast<CAnim*>(script->ReadSubExpr());
    int frame = script->ReadSubExpr();
    if (anim && anim->GetObjectClassTable()->Contains(&animClass)) {
        anim->player.SeekToFrame(frame);
        return reinterpret_cast<int>(anim);
    }
    return 0;
}
// !FUNC 0x00416df0 END

// !FUNC 0x00416e40 BEGIN
/* 416E40-416E80 00040 */
int CLevelScript::OpCollectionResize(CDSScript* script) {
    // Q14: Keep a local level script pointer so the release flag reuses the incoming argument slot.
    CLevelScript* level = static_cast<CLevelScript*>(script);
    CDSCollection* collection = reinterpret_cast<CDSCollection*>(level->ReadSubExpr());
    int size = level->ReadSubExpr();
    bool release = level->ReadSubExpr() != 0;
    if (collection)
        collection->CDSCollection_Resize(size, release);
    return reinterpret_cast<int>(collection);
}
// !FUNC 0x00416e40 END

// !FUNC 0x00416e80 BEGIN
/* 416E80-416ED3 00053 */
int CLevelScript::OpCollectionRemove(CDSScript* script) {
    // Q14: The level script local lets the release flag reuse the argument slot.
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
// !FUNC 0x00416e80 END

// !FUNC 0x00416ee0 BEGIN
/* 416EE0-416EF9 00019 */
int CLevelScript::OpFreeObject(CDSScript* script) {
    CDSObject* object = reinterpret_cast<CDSObject*>(script->ReadSubExpr());
    if (object)
        object->ReleaseObject();
    return 0;
}
// !FUNC 0x00416ee0 END

// !FUNC 0x00416f00 BEGIN
/* 416F00-416F23 00023 */
int CLevelScript::OpEnableFireThrough(CDSScript* script) {
    CGameView* view = reinterpret_cast<CGameView*>(script->ReadSubExpr());
    view->fireThrough = script->ReadSubExpr() != 0;
    return reinterpret_cast<int>(view);
}
// !FUNC 0x00416f00 END

// !FUNC 0x00418770 BEGIN
/* 418770-418798 00028 */
int CLevelScript::OpBindToSlot(CDSScript* script) {
    CGameView* view = reinterpret_cast<CGameView*>(script->ReadSubExpr());
    int slot = script->ReadSubExpr();
    static_cast<CLevelScript*>(script)->gaming->RegisterObjectAtSlot(view, static_cast<uchar>(slot));
    return reinterpret_cast<int>(view);
}
// !FUNC 0x00418770 END

// !FUNC 0x004187a0 BEGIN
/* 4187A0-4187F9 00059 */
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
// !FUNC 0x004187a0 END

// !FUNC 0x00418800 BEGIN
/* 418800-4188A1 000A1 */
int CLevelScript::OpCreateObstacle(CDSScript* script) {
    CLevelScript* level = static_cast<CLevelScript*>(script);
    RECT rect;
    rect.left = level->ReadSubExpr();
    rect.top = level->ReadSubExpr();
    rect.right = level->ReadSubExpr();
    rect.bottom = level->ReadSubExpr();
    return reinterpret_cast<int>(new CObstacle(rect));
}
// !FUNC 0x00418800 END

// !FUNC 0x004188b0 BEGIN
/* 4188B0-4188D4 00024 */
int CLevelScript::OpResortDepth(CDSScript* script) {
    CGameView* view = reinterpret_cast<CGameView*>(script->ReadSubExpr());
    if (view)
        static_cast<CLevelScript*>(script)->gaming->InsertEntityByDepth(view);
    return reinterpret_cast<int>(view);
}
// !FUNC 0x004188b0 END

// !FUNC 0x004188e0 BEGIN
/* 4188E0-418913 00033 */
int CLevelScript::OpTranslateTo(CDSScript* script) {
    CDSView* view = reinterpret_cast<CDSView*>(script->ReadSubExpr());
    int x = script->ReadSubExpr();
    int y = script->ReadSubExpr();
    if (view)
        view->SetPosition(x, y);
    return reinterpret_cast<int>(view);
}
// !FUNC 0x004188e0 END

// !FUNC 0x00418920 BEGIN
/* 418920-418942 00022 */
int CLevelScript::OpEvalSeq3(CDSScript* script) {
    int first = script->ReadSubExpr();
    script->ReadSubExpr();
    script->ReadSubExpr();
    return first;
}
// !FUNC 0x00418920 END

// !FUNC 0x00418950 BEGIN
/* 418950-418980 00030 */
int CLevelScript::OpPlaySlotSound(CDSScript* script) {
    int sound = script->ReadSubExpr();
    uchar slot = static_cast<uchar>(script->ReadSubExpr());
    static_cast<CLevelScript*>(script)->gaming->TriggerLevelScriptSound(slot, sound);
    return 0;
}
// !FUNC 0x00418950 END

// !FUNC 0x00418980 BEGIN
/* 418980-4189A8 00028 */
int CLevelScript::OpSetOpacity(CDSScript* script) {
    CBitmap* bitmap = reinterpret_cast<CBitmap*>(script->ReadSubExpr());
    int opacity = script->ReadSubExpr();
    if (bitmap)
        bitmap->GetImage()->opacity = static_cast<uchar>(opacity);
    return reinterpret_cast<int>(bitmap);
}
// !FUNC 0x00418980 END

// !FUNC 0x004189b0 BEGIN
/* 4189B0-4189DE 0002E */
int CLevelScript::OpSetTimerData(CDSScript* script) {
    int index = script->ReadSubExpr();
    int data = script->ReadSubExpr();
    static_cast<CLevelScript*>(script)->Scheduler_GetEventSlot(index)->userData = data;
    return index;
}
// !FUNC 0x004189b0 END

// !FUNC 0x004189e0 BEGIN
/* 4189E0-4189FD 0001D */
int CLevelScript::OpGetTimerData(CDSScript* script) {
    uint index = script->ReadSubExpr();
    return static_cast<CLevelScript*>(script)->Scheduler_GetEventSlot(index)->userData;
}
// !FUNC 0x004189e0 END

// !FUNC 0x00418a00 BEGIN
/* 418A00-418A48 00048 */
int CLevelScript::OpIsAnimationPlaying(CDSScript* script) {
    CGameView* view = reinterpret_cast<CGameView*>(script->ReadSubExpr());
    if (!view || !view->GetObjectClassTable()->Contains(&animClass))
        return 0;
    IDSUpdated::EventSlot* slot = static_cast<CAnim*>(view)->player.Scheduler_GetEventSlot(0);
    return (slot->flags & IDSUpdated::EventSlot::Suspended) != IDSUpdated::EventSlot::Suspended;
}
// !FUNC 0x00418a00 END

// !FUNC 0x00418a50 BEGIN
/* 418A50-418A81 00031 */
int CLevelScript::OpNewCollection(CDSScript*) {
    return reinterpret_cast<int>(new CDSCollection);
}
// !FUNC 0x00418a50 END

// !FUNC 0x00418a90 BEGIN
/* 418A90-418AA2 00012 */
int CLevelScript::OpCollectionCount(CDSScript* script) {
    CDSCollection* collection = reinterpret_cast<CDSCollection*>(script->ReadSubExpr());
    if (!collection)
        return 0;
    return collection->count;
}
// !FUNC 0x00418a90 END

// !FUNC 0x00418ab0 BEGIN
/* 418AB0-418AD8 00028 */
int CLevelScript::OpCollectionGet(CDSScript* script) {
    CDSCollection* collection = reinterpret_cast<CDSCollection*>(script->ReadSubExpr());
    int index = script->ReadSubExpr();
    if (!collection)
        return 0;
    return reinterpret_cast<int>(collection->items[index]);
}
// !FUNC 0x00418ab0 END

// !FUNC 0x00418ae0 BEGIN
/* 418AE0-418B16 00036 */
int CLevelScript::OpArraySet(CDSScript* script) {
    CDSCollection* collection = reinterpret_cast<CDSCollection*>(script->ReadSubExpr());
    int index = script->ReadSubExpr();
    void* item = reinterpret_cast<void*>(script->ReadSubExpr());
    if (!collection)
        return 0;
    collection->items[index] = item;
    return reinterpret_cast<int>(collection);
}
// !FUNC 0x00418ae0 END

// !FUNC 0x00418b20 BEGIN
/* 418B20-418B60 00040 */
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
// !FUNC 0x00418b20 END

// !FUNC 0x00418b60 BEGIN
/* 418B60-418BD6 00076 */
int CLevelScript::OpGetResource(CDSScript* script) {
    try {
        CBulanci* app = static_cast<CBulanci*>(dsApp);
        return reinterpret_cast<int>(app->game.GetResource(script->ReadI32()));
    } catch (CDSException*) {
        return 0;
    }
}
// !FUNC 0x00418b60 END

// !FUNC 0x0041a470 BEGIN
/* 41A470-41A493 00023 */
int CLevelScript::OpSetDepthOffset(CDSScript* script) {
    CGameView* view = reinterpret_cast<CGameView*>(script->ReadSubExpr());
    view->SetDepthOffset(script->ReadSubExpr());
    return reinterpret_cast<int>(view);
}
// !FUNC 0x0041a470 END

// !FUNC 0x0041a4a0 BEGIN
/* 41A4A0-41A4C5 00025 */
int CLevelScript::OpInsertView(CDSScript* script) {
    CGameView* view = reinterpret_cast<CGameView*>(script->ReadSubExpr());
    static_cast<CLevelScript*>(script)->gaming->CGaming_AddEntity(view, 0xff);
    return reinterpret_cast<int>(view);
}
// !FUNC 0x0041a4a0 END

// !FUNC 0x0041a4d0 BEGIN
/* 41A4D0-41A50D 0003D */
int CLevelScript::OpRemoveView(CDSScript* script) {
    CGameView* view = reinterpret_cast<CGameView*>(script->ReadSubExpr());
    static_cast<CLevelScript*>(script)->gaming->UnregisterAndRemoveObject(view);
    if (script->ReadSubExpr() && view) {
        view->ReleaseObject();
        return 0;
    }
    return reinterpret_cast<int>(view);
}
// !FUNC 0x0041a4d0 END

// !FUNC 0x0041bb00 BEGIN
/* 41BB00-41BB28 00028 */
int CLevelScript::OpSetMusic(CDSScript* script) {
    uint music = script->ReadI32();
    uint soundBank = script->ReadI32();
    static_cast<CLevelScript*>(script)->gaming->SetMusicAndSoundBank(music, soundBank);
    return 0;
}
// !FUNC 0x0041bb00 END

// !FUNC 0x0041bb30 BEGIN
/* 41BB30-41BB75 00045 */
int CLevelScript::OpDefineDangerZone(CDSScript* script) {
    CDSRect area(0, 0, 0, 0);
    uint id = ReadZone(&area, script);
    static_cast<CLevelScript*>(script)->gaming->AppendDangerZoneNode(id, &area, DangerZoneNode::Script, 0);
    return 0;
}
// !FUNC 0x0041bb30 END

// !FUNC 0x0041bb80 BEGIN
/* 41BB80-41BBD2 00052 */
int CLevelScript::OpDefineTraceArea(CDSScript* script) {
    CDSRect area(0, 0, 0, 0);
    uint id = ReadZone(&area, script);
    uint flags = script->ReadSubExpr() | DangerZoneNode::Script;
    static_cast<CLevelScript*>(script)->gaming->AppendDangerZoneNode(id, &area, flags, 0);
    return 0;
}
// !FUNC 0x0041bb80 END


// !FUNC 0x0041d820 BEGIN
/* 41D820-41D8E9 000C9 */
int CLevelScript::OpCreateBitmap(CDSScript* script) {
    CLevelScript* level = static_cast<CLevelScript*>(script);
    int x = level->ReadSubExpr();
    int y = level->ReadSubExpr();
    CBulanci* app = static_cast<CBulanci*>(dsApp);
    CDSObject* resource = app->game.GetResource(level->ReadI32());
    CDSImage::RasterRef image(resource);
    return reinterpret_cast<int>(new CBitmap(x, y, image));
}
// !FUNC 0x0041d820 END

// !FUNC 0x0041d8f0 BEGIN
/* 41D8F0-41D988 00098 */
int CLevelScript::OpLoadPreface(CDSScript* script) {
    CBulanci* app = static_cast<CBulanci*>(dsApp);
    CDSObject* resource = app->game.GetResource(script->ReadI32());
    CDSImage::RasterRef image(resource);
    CGaming* gaming = static_cast<CLevelScript*>(script)->gaming;
    gaming->preface = image.image;
    image.Detach();
    return 0;
}
// !FUNC 0x0041d8f0 END

// !FUNC 0x0041d990 BEGIN
/* 41D990-41DA42 000B2 */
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
// !FUNC 0x0041d990 END

// !FUNC 0x0041da50 BEGIN
/* 41DA50-41DADE 0008E */
int CLevelScript::OpCreateMine(CDSScript* script) {
    CLevelScript* level = static_cast<CLevelScript*>(script);
    int x = level->ReadSubExpr();
    int y = level->ReadSubExpr();
    return reinterpret_cast<int>(new CMina(level->gaming, x, y));
}
// !FUNC 0x0041da50 END

// !FUNC 0x0041e3e0 BEGIN
/* 41E3E0-41E42D 0004D */
int CLevelScript::OpKillObject(CDSScript* script) {
    uchar slot = static_cast<uchar>(script->ReadSubExpr());
    CGameView* view = static_cast<CLevelScript*>(script)->gaming->CGaming_GetObjectAtSlotSafe(slot);
    if (!view || view->GetObjectClassTable()->id != 0x7ec)
        return 0;
    return static_cast<CBulanek*>(view)->TeleportTo(-1, -1, false);
}
// !FUNC 0x0041e3e0 END

// !FUNC 0x0041e430 BEGIN
/* 41E430-41E4A9 00079 */
int CLevelScript::OpTeleportPlayerTo(CDSScript* script) {
    uchar slot = static_cast<uchar>(script->ReadSubExpr());
    int x = script->ReadSubExpr();
    int y = script->ReadSubExpr();
    bool force = script->ReadSubExpr() != 0;
    CGameView* view = static_cast<CLevelScript*>(script)->gaming->CGaming_GetObjectAtSlotSafe(slot);
    if (view && view->GetObjectClassTable()->id == 0x7ec)
        return static_cast<CBulanek*>(view)->TeleportTo(x, y, force);
    return 0;
}
// !FUNC 0x0041e430 END

// !FUNC 0x0041f610 BEGIN
/* 41F610-41F694 00084 */
int CLevelScript::OpFireShot(CDSScript* script) {
    CLevelScript* level = static_cast<CLevelScript*>(script);
    CGaming::ShotOrigin position;
    position.x = script->ReadSubExpr();
    position.y = script->ReadSubExpr();
    uchar direction = static_cast<uchar>(script->ReadSubExpr());
    uchar slot = static_cast<uchar>(script->ReadSubExpr());
    uchar flags = static_cast<uchar>(script->ReadSubExpr());
    const RECT* area = slot < 0xff ? &level->gaming->CGaming_GetObjectAtSlotSafe(slot)->GetBounds() : 0;
    level->gaming->SpawnBulletAndPlaySound(position, direction, slot, flags, area, 0);
    return 0;
}
// !FUNC 0x0041f610 END

// !FUNC 0x0041f6a0 BEGIN
/* 41F6A0-41F72E 0008E */
int CLevelScript::OpFireShotEx(CDSScript* script) {
    CLevelScript* level = static_cast<CLevelScript*>(script);
    CGaming::ShotOrigin position;
    position.x = script->ReadSubExpr();
    position.y = script->ReadSubExpr();
    uchar direction = static_cast<uchar>(script->ReadSubExpr());
    uchar slot = static_cast<uchar>(script->ReadSubExpr());
    uchar flags = static_cast<uchar>(script->ReadSubExpr());
    const CGaming::BulletFrameSet* frames = reinterpret_cast<const CGaming::BulletFrameSet*>(script->ReadSubExpr());
    const RECT* area = slot < 0xff ? &level->gaming->CGaming_GetObjectAtSlotSafe(slot)->GetBounds() : 0;
    level->gaming->SpawnBulletAndPlaySound(position, direction, slot, flags, area, frames);
    return 0;
}
// !FUNC 0x0041f6a0 END

// !FUNC 0x0041f730 BEGIN
/* 41F730-41F770 00040 */
int CLevelScript::OpInsertOpponent(CDSScript* script) {
    int color = script->ReadSubExpr();
    int hits = script->ReadSubExpr();
    int speed = script->ReadSubExpr();
    int weapon = script->ReadSubExpr();
    static_cast<CLevelScript*>(script)->gaming->InsertOpponent(color, hits, speed, weapon);
    return 0;
}
// !FUNC 0x0041f730 END

// !FUNC 0x00420610 BEGIN
/* 420610-420622 00012 */
int CLevelScript::OpInsertPlayers(CDSScript* script) {
    static_cast<CLevelScript*>(script)->gaming->InsertPlayers();
    return 0;
}
// !FUNC 0x00420610 END

// !FUNC 0x00420630 BEGIN
/* 420630-420642 00012 */
int CLevelScript::OpInsertVampires(CDSScript* script) {
    static_cast<CLevelScript*>(script)->gaming->InsertVampires();
    return 0;
}
// !FUNC 0x00420630 END


// !FUNC 0x00408ea0 BEGIN
/* 408EA0-408F07 00067 */
void* __cdecl CLevelScript::CreateObject() {
    return new CLevelScript;
}
// !FUNC 0x00408ea0 END

// !FUNC 0x00416a70 BEGIN
/* 416A70-416A87 00017 */
void CLevelScript::Bind(CGaming* gaming, CGame* game) {
    this->gaming = gaming;
    this->game = game;
}
// !FUNC 0x00416a70 END

// !FUNC 0x00416ce0 BEGIN
/* 416CE0-416D21 00041 */
uint CLevelScript::ReadZone(CDSRect* area, CDSScript* script) {
    uint id = script->ReadSubExpr();
    area->left = script->ReadSubExpr();
    area->top = script->ReadSubExpr();
    area->right = script->ReadSubExpr();
    area->bottom = script->ReadSubExpr();
    return id;
}
// !FUNC 0x00416ce0 END

// !FUNC 0x0041d6e0 BEGIN
/* 41D6E0-41D812 00132 */
int CLevelScript::OpCreateAnim(CDSScript* script) {
    CLevelScript* level = static_cast<CLevelScript*>(script);
    int x = level->ReadSubExpr();
    int y = level->ReadSubExpr();
    uchar flags = level->ReadU8();
    CAnim* anim = new CAnim(x, y, 0, 0);
    uchar count = level->ReadU8();
    while (count) {
        --count;
        CBulanci* app = static_cast<CBulanci*>(dsApp);
        CDSObject* resource = app->game.GetResource(level->ReadI32());
        CDSStreamReference<IDSVideoSource> sequence(resource, videoSourceInterface);
        anim->BindSequence(sequence);
    }
    anim->SetTrack(0, flags, 0);
    return reinterpret_cast<int>(anim);
}
// !FUNC 0x0041d6e0 END

// !FUNC 0x0047dfa0 BEGIN
// Compiler-generated cleanup for levelScriptClass.
// !FUNC 0x0047dfa0 END

// !FUNC 0x0047dfb0 BEGIN
// Compiler-generated cleanup for levelScriptReferenced.
// !FUNC 0x0047dfb0 END

// !FUNC 0x00408f10 BEGIN
// Null-preserving CDSObject to IDSReferenced cast.
// !FUNC 0x00408f10 END

// !FUNC 0x0047dfc0 BEGIN
// Compiler-generated cleanup for levelScriptResource.
// !FUNC 0x0047dfc0 END

// !FUNC 0x00422600 BEGIN
// Null-preserving CDSObject to IDSResource cast.
// !FUNC 0x00422600 END

// !FUNC 0x0047dfd0 BEGIN
// Compiler-generated cleanup for levelScriptUpdated.
// !FUNC 0x0047dfd0 END

// !FUNC 0x00408f30 BEGIN
// Null-preserving CDSObject to IDSUpdated cast.
// !FUNC 0x00408f30 END

// !FUNC 0x0041a0c0 BEGIN
/* 41A0C0-41A0E8 00028 */
// Q14: VC8 sees the slot lookup here and preserves ECX for removal.
void CGaming::DestroyObjectAtSlot(uchar slot) {
    if (slot != 0xff) {
        CGameView* entity = CGaming_GetObjectAtSlotSafe(slot);
        if (entity) {
            UnregisterAndRemoveObject(entity);
            entity->ReleaseObject();
        }
    }
}
// !FUNC 0x0041a0c0 END

// !FUNC 0x0041d280 BEGIN
/* 41D280-41D2BE 0003E */
void CGaming::PlaceWorldPickup(uchar kind, uchar slot, const CDSImage::Point& position) {
    DestroyObjectAtSlot(slot);
    CGameView* pickup = CreatePickup(kind, slot);
    pickup->SetPosition(position.x, position.y);
    CGaming_AddEntity(pickup, 1);
}
// !FUNC 0x0041d280 END

// !FUNC 0x0041d2c0 BEGIN
/* 41D2C0-41D2D1 00011 */
void CGaming::PlaceSpecialPickup(const CDSImage::Point& position) {
    PlaceWorldPickup(1, 100, position);
}
// !FUNC 0x0041d2c0 END

// !FUNC 0x0041d240 BEGIN
/* 41D240-41D27C 0003C */
CGameView* CGaming::CreatePickup(uchar kind, uchar slot) {
    CAnim* animation;
    CreateAnimation(&animation, pickupAnimationIds[kind], false);
    CGameView* pickup = animation;
    pickup->userData = reinterpret_cast<void*>(kind);
    RegisterObjectAtSlot(pickup, slot);
    return pickup;
}
// !FUNC 0x0041d240 END

// !FUNC 0x0041e2c0 BEGIN
/* 41E2C0-41E346 00086 */
void CGaming::SpawnPickupAndBroadcast(uchar kind) {
    uchar slot = 100;
    if (kind != 1) {
        for (slot = 101; slot < 108; ++slot) {
            if (!CGaming_GetObjectAtSlotSafe(slot))
                goto available;
        }
        return;
    }
available:
    CGameView* pickup = CreatePickup(kind, slot);
    RegisterEntity(pickup);
    if (kind == 1)
        game->SendSpecialPickupSpawn(&pickup->GetBounds());
    else
        game->SendPickupSpawn(kind, slot, &pickup->GetBounds());
}
// !FUNC 0x0041e2c0 END

// !FUNC 0x0041e350 BEGIN
/* 41E350-41E3DA 0008A */
void CGaming::SpawnRandomPickup() {
    if (!game->FirstLocalPlayer()) {
        int count = weaponCount;
        uchar kind = static_cast<uchar>(rand() * (count * 25 - 25) / 32768 / 25 + 1);
        if (kind >= 3)
            ++kind;
        if (kind == 1 && CGaming_GetObjectAtSlotSafe(100))
            kind = 4;
        if (kind < weaponCount)
            SpawnPickupAndBroadcast(kind);
    }
}
// !FUNC 0x0041e350 END

// !FUNC 0x0041bab0 BEGIN
/* 41BAB0-41BAFB 0004B */
void CLevelScript::QueueActiveTimers(CDynPtrArray* queue) {
    uint count = BeginTimerScan();
    while (count) {
        EventSlot* slot = Scheduler_GetEventSlot(--count);
        if (slot && !(slot->flags & EventSlot::Suspended))
            PauseEntry::Append(queue, PauseEntry::Timer, slot);
    }
}
// !FUNC 0x0041bab0 END
