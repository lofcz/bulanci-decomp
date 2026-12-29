#pragma once

#include "CDSView.h"
#include "GameEvent.h"
#include "CDSImage.h"
#include "CDSUpdatedItem.h"
#include "IDSStream.h"
class CDSAudioBank;
class CDSCollection;
class IDSAudioSource;
class CPauseDlg;

extern CDSStreamReference<CDSAudioBank> effectsBank;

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
    friend class CBulanek;
    friend class CLevelScript;
    enum Timer { BonusTimer, WeaponTimer, VampireTimer };
    enum BonusState { WaitingForBonus, BonusVisible };
    enum LevelResource {
        EffectsBank = 0x10003, TimeBonus = 0x100dc, AmmoBonus = 0x100dd,
        InvisibilityBonus = 0x10125, ShieldBonus = 0x10126,
        VampireLevel = 0x10144, PauseMusic = 0x1014b
    };
    enum ShotFlags {
        ShotMask = 3, PistolSound = 0x10, ShotgunSound = 0x20, EmptySound = 0x40, SoundMask = 0xf0
    };
    enum BonusSound {
        TimeSound = 31, InvisibilitySound, AmmoSound, OpponentBonusSound, ShieldSound
    };
    enum { NoCloseCommand = 0xffff, BasicWeaponCount = 2, ShotFrameCount = 16 };
    enum {
        BonusDelayMs = 25000, BonusLifetimeMs = 10000, WeaponDelayMs = 5000,
        TrainingWeaponDelayMs = 10000, VampireDelayMs = 7000
    };
    CDSStreamReference<CDSAudioBank> soundBank;
    CGame* game;
    CDSImage::RasterRef bulletFrames[ShotFrameCount];
    CGameView* objects[GameSlot::Count];
    CDynPtrArray shots;
    CDynPtrArray dangerZones;
    CDynPtrArray activeAreas;
    CDynPtrArray teleportPoints;
    uint reservedPlaybackData;
    int playbackPosition;
    CDsString musicName;
    bool musicEnabled;
    uint reservedPlaybackFlags;
    CDSView* entityRoot;
    CPanel* scorePanel;
    CAnim* bonuses[GameBonus::Count];
    CPauseDlg* pauseDialog;
    int pendingEndSounds;
    int bonusState;
    uchar reservedBonusState;
    uchar registerMode;
    CDSStreamReference<CLevelScript> script;
    CGameView* firstSortedEntity;
    CDSView* firstForegroundEntity;
    uint musicId;
    CDSStreamReference<CDSAudioPlayer> musicPlayer, pauseAudio;
    CDSStreamReference<IDSAudioSource> musicSource;
    CDSImage::RasterRef preface;
    ushort pendingCloseCommand;
    int weaponCount;

    CBulanek* PlayerAt(uchar slot);
    CGameView* FirstEntity() const;
public:
    enum { ClassId = 0x7ed };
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
    void InsertOpponent(int color, int hits, int speed, int weapon);
    void UpdateRoundState(CBulanek* actor);
    void SpawnPlayer(uchar slot, int color, int hits, int speed, int weapon);
    void SpawnPlayerAtSlot(uchar slot);
    void SetAmbientMode(int mode);
    void SendZoneEvent(DangerZoneNode* zone, bool entered);
    void FreeDangerZones();
    void DispatchZoneTransition(uint slot, DangerZoneNode* zone, bool entered);
    void UpdateZoneState(uint slot, bool inside, DangerZoneNode* zone, bool invisible);
    void FireBitmapEvent(CGameView* view, ushort eventId);
    int FireSlotPlacedEvent(uchar slot, uchar owner, uchar direction);
    void FireSlotDisplacedEvent(uchar slot, uchar victim);
    void CheckTraceAreasForEntity(DangerZoneNode* zone, uint slot, CDSRect* area, bool invisible);
    void CheckTraceAreasForSlot(uint slot, DangerZoneNode* zone);
    void UpdateTraceAreas(DangerZoneNode* zone);
    void ReleaseDangerZoneNode(DangerZoneNode* zone);
    void TickPlayerCollisions(CBulanek* actor);
    void SendScriptEvent(uchar slot, ushort message, uint first, uint second);
    bool IsPlayerSlotOccupied(uchar slot);
    void ResolvePlayerHit(uchar slot, uchar owner, uchar direction, CDSImage::Point* coords, bool notify);
    uchar GetWeaponKindAtSlot(uchar slot);
    bool TryGetPlayerCoords(uchar slot, CDSImage::Point* coords);
    void OnRemoteReload(uchar slot);
    void OnRemotePickup(uchar slot, uchar kind, uchar itemSlot);
    void OnRemoteSpecialPickup(uchar slot);
    void OnRemoteRespawn(uchar slot, uchar direction, const int* position);
    void OnRemotePrimaryAction(uchar slot);
    struct ShotOrigin { int x, y; };
    void TriggerLevelScriptSound(uchar slot, int sound);
    void SpawnBulletAndPlaySound(const ShotOrigin& origin, uchar direction, uchar slot, uchar flags,
                                            const RECT* area, const CDSCollection* frames);
    IDSImage* LookupBulletFrameStrip(uchar direction, const CDSCollection* frames, uchar kind);
    CGameView* SpatialQuery(const CDSRect& proposed, const CDSRect& previous, CDSRect* overlap,
                                         bool includePrevious, bool excludeFlagged);
    void PostTeamScoreHudEvent(uchar bonus, uchar player, uchar remote);
    void PostOpposingHudEvent(uchar bonus, uchar player, uchar remote);
    CGameView* CGaming_GetObjectAtSlotSafe(uchar slot);
    virtual bool CDSView_OnKeyDown(uchar key, bool systemKey);
    virtual bool CDSView_OnKeyUp(uchar key, bool systemKey);
    CGameView* CGaming_GetObjectAtSlotUnchecked(uchar slot);
    bool CGaming_IsRoundEndTransitionComplete();
    void PostRespawnForDeadPlayer();
    int CGaming_CountActiveEntities();
    int CountScriptOpponents();
    void UnregisterAndRemoveObject(CGameView* entity);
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
    virtual void OnShow(uchar shown);
    void RunPreMatchModal();
    virtual void CDSApp_RouteSyntheticCloseEvent(ushort message, uint first, uint second);
    void SpawnRandomPickup();
    void DestroyObjectAtSlot(uchar slot);

    void PlaceWorldPickup(uchar kind, uchar slot, const CDSImage::Point& position);

    void PlaceSpecialPickup(const CDSImage::Point& position);

    CGameView* CreatePickup(uchar kind, uchar slot);
    void SpawnPickupAndBroadcast(uchar kind);
    virtual void OnTimer(uint index);
    void RespawnPlayer(CBulanek* actor);
    virtual void OnEvent(ushort message, uint first, uint second);

    void CGaming_SetEntityRegisterMode(uchar mode);
    void UpdateScoreHud(CBulanek* actor);
    int CExplosion_CollectEntitiesInBlastRect(const RECT* area, CGameView** hits, char excludeFireThrough);
    void InsertEntityByDepth(CGameView* entity);
    void OnPlayerCollectItem(CBulanek* actor, CGameView* item, uint kind);
    void PlaceAtSafeLocation(CGameView* actor);
    void RegisterEntity(CGameView* entity);
    void CreateAnimation(CAnim** result, uint resourceId, bool registerEntity);
    bool CreateTeleportPair(CBulanek* actor, int x, int y, bool force);
    int CExplosion_CollectLandminesInBlastRect(const RECT* area, CGameView** hits);
    void CGaming_AddEntity(CGameView* entity, uchar layer);
    DangerZoneNode* AppendDangerZoneNode(uint id, const CDSRect* area, uint flags, CGameView* owner);
    void LoadBackgroundMusic(const CDsString& path);
    void SetMusicAndSoundBank(uint music, uint bank);
    explicit CGaming(CGame* owner);
};

STATIC_ASSERT(sizeof(CGaming) == 0x36c);
