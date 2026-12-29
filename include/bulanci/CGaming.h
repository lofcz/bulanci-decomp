#pragma once

#include "CDSView.h"
#include "GameEvent.h"
#include "CWeapon.h"
#include "CDSImage.h"
#include "CDSUpdatedItem.h"
#include "IDSStream.h"
#include <stdlib.h>
class CDSAudioBank;
class CDSCollection;
class IDSAudioSource;
class CPauseDlg;

class CAnim;
class CBulanek;
class CDSAudioPlayer;
class CGame;
class CGameView;
class CLevelScript;
class CPanel;

struct DangerZoneNode {
    enum { OpponentBitBase = 0x88 };
    enum { Script = 1, IncludeInvisible = 2, RequireContainment = 4, IncludeOpponents = 8 };
    uint id;
    uint state;
    CDSRect bounds;
    uint flags;
    CGameView* owner;
};
STATIC_ASSERT(sizeof(DangerZoneNode) == 0x20);

class CGaming : public CDSView, public IDSUpdated {
    static CDSInterfaceLink updatedLink;

    friend class CBulanek;
    friend class CLevelScript;
    enum Timer { BonusTimer, WeaponTimer, VampireTimer };
    enum BonusState { WaitingForBonus, BonusVisible };
    enum ShotFlags {
        ShotMask = 3, PistolSound = 0x10, ShotgunSound = 0x20, EmptySound = 0x40, SoundMask = 0xf0
    };
    enum BonusSound {
        TimeSound = 31, InvisibilitySound, AmmoSound, OpponentBonusSound, ShieldSound
    };
    enum { NoCloseCommand = 0xffff, BasicWeaponCount = 2, ShotFrameCount = (ShotMask + 1) * GameDirection::Count };
    enum {
        BonusDelayMs = 25000, BonusLifetimeMs = 10000, WeaponDelayMs = 5000,
        TrainingWeaponDelayMs = 10000, VampireDelayMs = 7000
    };
    CDSReference<CDSAudioBank> soundBank;
    CGame* game;
    CDSImage::RasterRef bulletFrames[ShotFrameCount];
    CGameView* objects[GameSlot::Count];
    CDynPtrArray shots;
    CDynPtrArray dangerZones;
    CDynPtrArray reservedItems;
    CDynPtrArray teleportPoints;
    uint : 32;
    int reservedValue;
    CDsString reservedText;
    bool reservedFlag;
    uint : 32;
    CDSView* entityRoot;
    CPanel* scorePanel;
    CAnim* bonuses[GameBonus::Count];
    CPauseDlg* pauseDialog;
    int pendingEndSounds;
    int bonusState;
    uchar : 8;
    uchar insertLayer;
    CDSReference<CLevelScript> script;
    CGameView* firstSortedEntity;
    CDSView* firstForegroundEntity;
    uint musicId;
    CDSReference<CDSAudioPlayer> musicPlayer, pauseAudio;
    CDSReference<IDSAudioSource> musicSource;
    CDSImage::RasterRef preface;
    ushort pendingCloseCommand;
    int weaponCount;

    CBulanek* PlayerAt(uchar slot);
    CGameView* FirstEntity() const;
public:
    enum { ClassId = 0x7ed };
    static ClassRegEntry classInfo;
    static void* CreateObject();
    void SpawnSpecialPickupIfAllowed(bool force);
    CDSView* GetEntityRoot() const { return entityRoot; }
    CDSImage::Raster* GetPreface() const { return preface; }
    void LoadLevelMusic();
    void ShowCountdown(ushort seconds);
    void EquipPlayerWeapon(uchar slot, uchar kind);
    void ReceiveCustomScriptPayload(IDSStream* stream);
    bool DispatchPlayerAction(uchar slot, uchar action, bool pressed);
    void ReceivePlayerState(uchar slot, uchar action, const CDSImage::Point& position);
    virtual CDSObject* GetOwner() { return this; }
    virtual void ReleaseObject() { delete this; }
    virtual void Render() { CDSView::Render(); }
    void RegisterObjectAtSlot(CGameView* entity, uchar slot);
    void InsertVampires();
    void InsertPlayers();
    void InsertOpponent(int color, int hits, int speedPercent, int weapon);
    void UpdateRoundState(CBulanek* actor);
    void SpawnPlayer(uchar slot, int color, int hits, int speedPercent, int weapon);
    void SpawnPlayerAtSlot(uchar slot);
    void SetBonusState(int mode);
    void SendZoneEvent(DangerZoneNode* zone, bool entered);
    void FreeDangerZones();
    void DispatchZoneTransition(uint slot, DangerZoneNode* zone, bool entered);
    void UpdateZoneState(uint slot, bool inside, DangerZoneNode* zone, bool invisible);
    void OnScriptImageNotify(CGameView* view, ushort marker);
    int OnScriptHit(uchar victim, uchar attacker, uchar flags);
    void OnScriptHitSuccess(uchar attacker, uchar victim);
    void CheckTraceAreasForEntity(DangerZoneNode* zone, uint slot, CDSRect* area, bool invisible);
    void CheckTraceAreasForSlot(uint slot, DangerZoneNode* zone);
    void UpdateTraceAreas(DangerZoneNode* zone);
    void ReleaseDangerZoneNode(DangerZoneNode* zone);
    void TickPlayerCollisions(CBulanek* actor);
    void SendScriptEvent(uchar slot, ushort message, uint first, uint second);
    bool IsPlayerSlotOccupied(uchar slot);
    void ResolvePlayerHit(uchar slot, uchar owner, uchar hitFlags, CDSImage::Point* coords, bool notify);
    CWeapon::Kind GetWeaponKindAtSlot(uchar slot);
    bool TryGetPlayerCoords(uchar slot, CDSImage::Point* coords);
    void OnRemoteReload(uchar slot);
    void OnRemotePickup(uchar slot, uchar kind, uchar itemSlot);
    void OnRemoteSpecialPickup(uchar slot);
    void OnRemoteRespawn(uchar slot, uchar direction, const CDSImage::Point* position);
    void OnRemotePrimaryAction(uchar slot);
    static int RandomBelow(int count) { return rand() * count / (RAND_MAX + 1); }
    static int RandomRange(int lower, int upper);
    void TriggerLevelScriptSound(uchar slot, int sound);
    void SpawnBulletAndPlaySound(const POINT& origin, uchar direction, uchar slot, uchar flags,
                                            const RECT* area, const CDSCollection* frames);
    IDSImage* LookupBulletFrameStrip(uchar direction, const CDSCollection* frames, uchar kind);
    CGameView* SpatialQuery(const CDSRect& proposed, const CDSRect& previous, CDSRect* overlap,
                                         bool includePrevious, bool excludeFlagged);
    void ShowBonus(uchar bonus, uchar player, bool remote);
    void HideBonus(uchar bonus, uchar player, bool remote);
    CGameView* FindEntity(uchar slot);
    virtual bool OnKeyDown(uchar key, bool systemKey);
    virtual bool OnKeyUp(uchar key, bool systemKey);
    CGameView* EntityAt(uchar slot);
    bool EndSoundsFinished();
    void PostRespawnForDeadPlayer();
    int CountActiveEntities();
    int CountScriptOpponents();
    void DetachEntity(CGameView* entity);
    template<class T> void DestroyEntity(T* const& entity) {
        DetachEntity(entity);
        entity->ReleaseObject();
    }
    template<class T> void ClearEntity(T*& entity) {
        if (entity) {
            DestroyEntity(entity);
            entity = NULL;
        }
    }
    void ClearAllEntities();
    void RemovePickups();
    void ReleasePickup(CAnim*& pickup);
    void RemoveExpiredShots();
    CGaming();
    virtual ClassRegEntry* GetObjectClassTable();
    void RemoveTeleportPoints(CBulanek* actor);
    void ShowRandomPickup();
    void RetestTraceAreasForEntity(CBulanek* actor);
    void CollectPauseTimers(CDynPtrArray* entries);
    virtual ~CGaming();
    virtual void OnShow(bool shown);
    void RunPauseDialog();
    virtual void OnCommand(ushort message, uint first, uint second);
    void SpawnRandomPickup();
    void DestroyObjectAtSlot(uchar slot);

    void PlaceWorldPickup(uchar kind, uchar slot, const CDSImage::Point& position);

    void PlaceSpecialPickup(const CDSImage::Point& position);

    CGameView* CreatePickup(uchar kind, uchar slot);
    void SpawnPickupAndBroadcast(uchar kind);
    virtual void OnTimer(uint index);
    void RespawnPlayer(CBulanek* actor);
    virtual void OnEvent(ushort message, uint first, uint second);

    void SetInsertLayer(uchar mode);
    void UpdateScoreHud(CBulanek* actor);
    int CollectEntitiesInRect(const RECT* area, CGameView** hits, char excludeFireThrough);
    void InsertEntityByDepth(CGameView* entity);
    void OnPlayerCollectItem(CBulanek* actor, CGameView* item, uint kind);
    void PlaceAtSafeLocation(CGameView* actor);
    void RegisterEntity(CGameView* entity);
    void CreateAnimation(CAnim** result, uint resourceId, bool registerEntity);
    bool CreateTeleportPair(CBulanek* actor, int x, int y, bool force);
    int CollectMinesInRect(const RECT* area, CGameView** hits);
    void AddEntity(CGameView* entity, uchar layer);
    DangerZoneNode* AppendDangerZoneNode(uint id, const CDSRect* area, uint flags, CGameView* owner);
    void LoadBackgroundMusic(const CDsString& path);
    void SetMusicAndSoundBank(uint music, uint bank);
    explicit CGaming(CGame* owner);
};

STATIC_ASSERT(sizeof(CGaming) == 0x36c);
