#ifndef _C_GAMING
#define _C_GAMING

#include "CDSView.h"
#include "GameEvent.h"
#include "CDSImage.h"
#include "CDSUpdatedItem.h"
#include "IDSStream.h"
class CDSAudioBank;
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
public:
    enum { ClassId = 0x7ed };
    // !DECL 0x0041be70 BEGIN
    static void* CreateObject();
    // !DECL 0x0041be70 END
    // !DECL 0x0041f1d0 BEGIN
    void SpawnSpecialPickupIfAllowed(bool force);
    // !DECL 0x0041f1d0 END
    CDSView* GetEntityRoot() const { return entityRoot; }
    CDSImage::Raster* GetPreface() const { return preface; }
    // !DECL 0x0041d2e0 BEGIN
    void LoadLevelMusic();
    // !DECL 0x0041d2e0 END
    // !DECL 0x00419d60 BEGIN
    void ShowCountdown(ushort seconds);
    // !DECL 0x00419d60 END
    // !DECL 0x0041f210 BEGIN
    void EquipPlayerWeapon(uchar slot, uchar kind);
    // !DECL 0x0041f210 END
    // !DECL 0x004185a0 BEGIN
    void ReceiveCustomScriptPayload(IDSStream* stream);
    // !DECL 0x004185a0 END
    // !DECL 0x004209b0 BEGIN
    bool DispatchPlayerAction(uchar slot, uchar action, bool pressed);
    // !DECL 0x004209b0 END
    // !DECL 0x004209f0 BEGIN
    void ReceivePlayerState(uchar slot, uchar action, const CDSImage::Point& position);
    // !DECL 0x004209f0 END
    virtual CDSObject* GetOwner() { return this; }
    virtual void ReleaseObject() { delete this; }
    virtual void Render() { CDSView::Render(); }
    // !DECL 0x00417fb0 BEGIN
    void RegisterObjectAtSlot(CGameView* entity, uchar slot);
    // !DECL 0x00417fb0 END
    // !DECL 0x00420550 BEGIN
    void InsertVampires();
    // !DECL 0x00420550 END
    // !DECL 0x004205a0 BEGIN
    void InsertPlayers();
    // !DECL 0x004205a0 END
    // !DECL 0x0041f5d0 BEGIN
    void InsertOpponent(int color, int hits, int speed, int weapon);
    // !DECL 0x0041f5d0 END
    // !DECL 0x0041f350 BEGIN
    void UpdateRoundState(CBulanek* actor);
    // !DECL 0x0041f350 END
    // !DECL 0x0041f500 BEGIN
    void SpawnPlayer(uchar slot, int color, int hits, int speed, int weapon);
    // !DECL 0x0041f500 END
    // !DECL 0x00420530 BEGIN
    void SpawnPlayerAtSlot(uchar slot);
    // !DECL 0x00420530 END
    // !DECL 0x00417c80 BEGIN
    void SetAmbientMode(int mode);
    // !DECL 0x00417c80 END
    // !DECL 0x004167e0 BEGIN
    void SendZoneEvent(DangerZoneNode* zone, bool entered);
    // !DECL 0x004167e0 END
    // !DECL 0x00417ce0 BEGIN
    void FreeDangerZones();
    // !DECL 0x00417ce0 END
    // !DECL 0x00417d20 BEGIN
    void DispatchZoneTransition(uint slot, DangerZoneNode* zone, bool entered);
    // !DECL 0x00417d20 END
    // !DECL 0x00417dd0 BEGIN
    void UpdateZoneState(uint slot, bool inside, DangerZoneNode* zone, bool invisible);
    // !DECL 0x00417dd0 END
    // !DECL 0x00418260 BEGIN
    void FireBitmapEvent(CGameView* view, ushort eventId);
    // !DECL 0x00418260 END
    // !DECL 0x00418290 BEGIN
    int FireSlotPlacedEvent(uchar slot, uchar owner, uchar direction);
    // !DECL 0x00418290 END
    // !DECL 0x004182d0 BEGIN
    void FireSlotDisplacedEvent(uchar slot, uchar victim);
    // !DECL 0x004182d0 END
    // !DECL 0x00419e90 BEGIN
    void CheckTraceAreasForEntity(DangerZoneNode* zone, uint slot, CDSRect* area, bool invisible);
    // !DECL 0x00419e90 END
    // !DECL 0x00419f70 BEGIN
    void CheckTraceAreasForSlot(uint slot, DangerZoneNode* zone);
    // !DECL 0x00419f70 END
    // !DECL 0x00419fd0 BEGIN
    void UpdateTraceAreas(DangerZoneNode* zone);
    // !DECL 0x00419fd0 END
    // !DECL 0x0041b4a0 BEGIN
    void ReleaseDangerZoneNode(DangerZoneNode* zone);
    // !DECL 0x0041b4a0 END
    // !DECL 0x0041f0c0 BEGIN
    void TickPlayerCollisions(CBulanek* actor);
    // !DECL 0x0041f0c0 END
    // !DECL 0x00416830 BEGIN
    void SendScriptEvent(uchar slot, ushort message, uint first, uint second);
    // !DECL 0x00416830 END
    // !DECL 0x00417e40 BEGIN
    bool IsPlayerSlotOccupied(uchar slot);
    // !DECL 0x00417e40 END
    // !DECL 0x00417e80 BEGIN
    void ResolvePlayerHit(uchar slot, uchar owner, uchar direction, CDSImage::Point* coords, bool notify);
    // !DECL 0x00417e80 END
    // !DECL 0x00417f80 BEGIN
    uchar GetWeaponKindAtSlot(uchar slot);
    // !DECL 0x00417f80 END
    // !DECL 0x0041a0f0 BEGIN
    bool TryGetPlayerCoords(uchar slot, CDSImage::Point* coords);
    // !DECL 0x0041a0f0 END
    // !DECL 0x004180c0 BEGIN
    void OnRemoteReload(uchar slot);
    // !DECL 0x004180c0 END
    // !DECL 0x0041f010 BEGIN
    void OnRemotePickup(uchar slot, uchar kind, uchar itemSlot);
    // !DECL 0x0041f010 END
    // !DECL 0x0041f030 BEGIN
    void OnRemoteSpecialPickup(uchar slot);
    // !DECL 0x0041f030 END
    // !DECL 0x00420510 BEGIN
    void OnRemoteRespawn(uchar slot, uchar direction, const int* position);
    // !DECL 0x00420510 END
    // !DECL 0x00420a70 BEGIN
    void OnRemotePrimaryAction(uchar slot);
    // !DECL 0x00420a70 END
    struct ShotOrigin { int x, y; };
    struct BulletFrameSet {
        uchar unknown00[8];
        CDSObject** images;
    };
    // !DECL 0x00418000 BEGIN
    void TriggerLevelScriptSound(uchar slot, int sound);
    // !DECL 0x00418000 END
    // !DECL 0x0041f230 BEGIN
    void SpawnBulletAndPlaySound(const ShotOrigin& origin, uchar direction, uchar slot, uchar flags,
                                            const RECT* area, const BulletFrameSet* custom);
    // !DECL 0x0041f230 END
    // !DECL 0x00417f40 BEGIN
    IDSImage* LookupBulletFrameStrip(uchar direction, const BulletFrameSet* custom, uchar kind);
    // !DECL 0x00417f40 END
    // !DECL 0x00418300 BEGIN
    CGameView* SpatialQuery(const CDSRect& proposed, const CDSRect& previous, CDSRect* overlap,
                                         bool includePrevious, bool excludeFlagged);
    // !DECL 0x00418300 END
    // !DECL 0x004169a0 BEGIN
    void PostTeamScoreHudEvent(uchar bonus, uchar player, uchar remote);
    // !DECL 0x004169a0 END
    // !DECL 0x00416a10 BEGIN
    void PostOpposingHudEvent(uchar bonus, uchar player, uchar remote);
    // !DECL 0x00416a10 END
    // !DECL 0x00416810 BEGIN
    CGameView* CGaming_GetObjectAtSlotSafe(uchar slot);
    // !DECL 0x00416810 END
    // !DECL 0x00416860 BEGIN
    virtual bool CDSView_OnKeyDown(uchar key, bool systemKey);
    // !DECL 0x00416860 END
    // !DECL 0x004168a0 BEGIN
    virtual bool CDSView_OnKeyUp(uchar key, bool systemKey);
    // !DECL 0x004168a0 END
    // !DECL 0x004168d0 BEGIN
    CGameView* CGaming_GetObjectAtSlotUnchecked(uchar slot);
    // !DECL 0x004168d0 END
    // !DECL 0x004168e0 BEGIN
    bool CGaming_IsRoundEndTransitionComplete();
    // !DECL 0x004168e0 END
    // !DECL 0x004168f0 BEGIN
    void PostRespawnForDeadPlayer();
    // !DECL 0x004168f0 END
    // !DECL 0x00416940 BEGIN
    int CGaming_CountActiveEntities();
    // !DECL 0x00416940 END
    // !DECL 0x00416970 BEGIN
    int CountScriptOpponents();
    // !DECL 0x00416970 END
    // !DECL 0x00419ca0 BEGIN
    void UnregisterAndRemoveObject(CGameView* entity);
    // !DECL 0x00419ca0 END
    // !DECL 0x00419d20 BEGIN
    void ClearAllEntities();
    // !DECL 0x00419d20 END
    // !DECL 0x00419e40 BEGIN
    void RemovePickups();
    // !DECL 0x00419e40 END
    // !DECL 0x0041a270 BEGIN
    void ReleasePickup(CAnim*& pickup);
    // !DECL 0x0041a270 END
    // !DECL 0x0041a2a0 BEGIN
    void RemoveExpiredShots();
    // !DECL 0x0041a2a0 END
    // !DECL 0x0041ab70 BEGIN
    CGaming();
    // !DECL 0x0041ab70 END
    // !DECL 0x0041aca0 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x0041aca0 END
    // !DECL 0x0041acb0 BEGIN
    // !DECL 0x0041acb0 END
    // !DECL 0x0041acc0 BEGIN
    // !DECL 0x0041acc0 END
    // !DECL 0x0041acd0 BEGIN
    // !DECL 0x0041acd0 END
    // !DECL 0x0041ace0 BEGIN
    // !DECL 0x0041ace0 END
    // !DECL 0x0041b3b0 BEGIN
    void RemoveTeleportPoints(CBulanek* actor);
    // !DECL 0x0041b3b0 END
    // !DECL 0x0041b500 BEGIN
    void ShowRandomPickup();
    // !DECL 0x0041b500 END
    // !DECL 0x0041b5a0 BEGIN
    void RetestTraceAreasForEntity(CBulanek* actor);
    // !DECL 0x0041b5a0 END
    // !DECL 0x0041b620 BEGIN
    void CollectPauseTimers(CDynPtrArray* entries);
    // !DECL 0x0041b620 END
    // !DECL 0x0041b850 BEGIN
    virtual ~CGaming();
    // !DECL 0x0041b850 END
    // !DECL 0x0041bee0 BEGIN
    // !DECL 0x0041bee0 END
    // !DECL 0x0041c140 BEGIN
    virtual void OnShow(uchar shown);
    // !DECL 0x0041c140 END
    // !DECL 0x0041c290 BEGIN
    void RunPreMatchModal();
    // !DECL 0x0041c290 END
    // !DECL 0x0041d5f0 BEGIN
    virtual void CDSApp_RouteSyntheticCloseEvent(ushort message, uint first, uint second);
    // !DECL 0x0041d5f0 END
    // !DECL 0x0041e350 BEGIN
    void SpawnRandomPickup();
    // !DECL 0x0041e350 END
    // !DECL 0x0041a0c0 BEGIN
    void DestroyObjectAtSlot(uchar slot);
    // !DECL 0x0041a0c0 END

    // !DECL 0x0041d280 BEGIN
    void PlaceWorldPickup(uchar kind, uchar slot, const CDSImage::Point& position);
    // !DECL 0x0041d280 END

    // !DECL 0x0041d2c0 BEGIN
    void PlaceSpecialPickup(const CDSImage::Point& position);
    // !DECL 0x0041d2c0 END

    // !DECL 0x0041d240 BEGIN
    CGameView* CreatePickup(uchar kind, uchar slot);
    // !DECL 0x0041d240 END
    // !DECL 0x0041e2c0 BEGIN
    void SpawnPickupAndBroadcast(uchar kind);
    // !DECL 0x0041e2c0 END
    // !DECL 0x0041f050 BEGIN
    virtual void OnTimer(uint index);
    // !DECL 0x0041f050 END
    // !DECL 0x00420480 BEGIN
    void RespawnPlayer(CBulanek* actor);
    // !DECL 0x00420480 END
    // !DECL 0x004206a0 BEGIN
    virtual void OnEvent(ushort message, uint first, uint second);
    // !DECL 0x004206a0 END

    // !DECL 0x004168c0 BEGIN
    void CGaming_SetEntityRegisterMode(uchar mode);
    // !DECL 0x004168c0 END
    // !DECL 0x004180e0 BEGIN
    void UpdateScoreHud(CBulanek* actor);
    // !DECL 0x004180e0 END
    // !DECL 0x004183d0 BEGIN
    int CExplosion_CollectEntitiesInBlastRect(const RECT* area, CGameView** hits, char excludeFireThrough);
    // !DECL 0x004183d0 END
    // !DECL 0x004184a0 BEGIN
    void InsertEntityByDepth(CGameView* entity);
    // !DECL 0x004184a0 END
    // !DECL 0x0041a020 BEGIN
    void OnPlayerCollectItem(CBulanek* actor, CGameView* item, uint kind);
    // !DECL 0x0041a020 END
    // !DECL 0x0041a140 BEGIN
    void PlaceAtSafeLocation(CGameView* actor);
    // !DECL 0x0041a140 END
    // !DECL 0x0041b390 BEGIN
    void RegisterEntity(CGameView* entity);
    // !DECL 0x0041b390 END
    // !DECL 0x0041cfb0 BEGIN
    void CreateAnimation(CAnim** result, uint resourceId, bool registerEntity);
    // !DECL 0x0041cfb0 END
    // !DECL 0x0041d090 BEGIN
    bool CreateTeleportPair(CBulanek* actor, int x, int y, bool force);
    // !DECL 0x0041d090 END
    // !DECL 0x0041a2f0 BEGIN
    int CExplosion_CollectLandminesInBlastRect(const RECT* area, CGameView** hits);
    // !DECL 0x0041a2f0 END
    // !DECL 0x0041a390 BEGIN
    void CGaming_AddEntity(CGameView* entity, uchar layer);
    // !DECL 0x0041a390 END
    // !DECL 0x0041b420 BEGIN
    DangerZoneNode* AppendDangerZoneNode(uint id, const CDSRect* area, uint flags, CGameView* owner);
    // !DECL 0x0041b420 END
    // !DECL 0x0041b6d0 BEGIN
    void LoadBackgroundMusic(const CDsString& path);
    // !DECL 0x0041b6d0 END
    // !DECL 0x0041ba60 BEGIN
    void SetMusicAndSoundBank(uint music, uint bank);
    // !DECL 0x0041ba60 END
    // !DECL 0x0041ff90 BEGIN
    explicit CGaming(CGame* owner);
    // !DECL 0x0041ff90 END
};

STATIC_ASSERT(sizeof(CGaming) == 0x36c);
#endif
