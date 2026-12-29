#ifndef _C_GAMING
#define _C_GAMING

#include "CDSView.h"
#include "CDSImage.h"
#include "CDSUpdatedItem.h"
#include "IDSStream.h"
class CDSAudioBank;
class IDSAudioSource;
class CPauseDlg;

extern CDSStreamReference<CDSAudioBank> effectsBank;

struct DangerZoneNode {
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
    enum { PlayerSlot = 32, OpponentSlot = 36, PlayerCount = 4, SlotCount = 128 };
    CDSStreamReference<CDSAudioBank> soundBank;
    CGame* game;
    CDSImage::RasterRef bulletFrames[16];
    CGameView* objects[SlotCount];
    CDynPtrArray shots;
    CDynPtrArray dangerZones;
    CDynPtrArray activeAreas;
    CDynPtrArray teleportPoints;
    int unknown308, unknown30C;
    CDsString musicName;
    bool musicEnabled;
    uint unknown318;
    CDSView* entityRoot;
    CPanel* scorePanel;
    CAnim* pickups[4];
    CPauseDlg* pauseDialog;
    int roundEndWait;
    int ambientMode;
    uchar unknown340;
    uchar registerMode;
    CDSStreamReference<CLevelScript> script;
    CGameView* firstEntity;
    CDSView* entityEnd;
    uint musicId;
    CDSStreamReference<CDSAudioPlayer> musicPlayer, pauseAudio;
    CDSStreamReference<IDSAudioSource> musicSource;
    CDSImage::RasterRef preface;
    ushort pendingCloseCommand;
    int weaponCount;
public:
    enum { ClassId = 0x7ed };
	// !DECL 0x0041be70 BEGIN
	/* 41BE70 */ static void* CreateObject();
	// !DECL 0x0041be70 END
    // !DECL 0x0041f1d0 BEGIN
    /* 41F1D0 */ void SpawnSpecialPickupIfAllowed(bool force);
    // !DECL 0x0041f1d0 END
    CDSView* GetEntityRoot() const { return entityRoot; }
    CDSImage::Raster* GetPreface() const { return preface; }
    // !DECL 0x0041d2e0 BEGIN
    /* 41D2E0 */ void LoadLevelMusic();
    // !DECL 0x0041d2e0 END
    // !DECL 0x00419d60 BEGIN
    /* 419D60 */ void ShowCountdown(ushort seconds);
    // !DECL 0x00419d60 END
    // !DECL 0x0041f210 BEGIN
    /* 41F210 */ void EquipPlayerWeapon(uchar slot, uchar kind);
    // !DECL 0x0041f210 END
    // !DECL 0x004185a0 BEGIN
    /* 4185A0 */ void ReceiveCustomScriptPayload(IDSStream* stream);
    // !DECL 0x004185a0 END
    // !DECL 0x004209b0 BEGIN
    /* 4209B0 */ bool DispatchPlayerAction(uchar slot, uchar action, bool pressed);
    // !DECL 0x004209b0 END
    // !DECL 0x004209f0 BEGIN
    /* 4209F0 */ void ReceivePlayerState(uchar slot, uchar action, const CDSImage::Point& position);
    // !DECL 0x004209f0 END
    virtual CDSObject* GetOwner() { return this; }
    virtual void ReleaseObject() { delete this; }
    // The linker folds this forwarding override with CBulanci::Render at 4167D0.
    virtual void Render() { CDSView::Render(); }
	// !DECL 0x00417fb0 BEGIN
	/* 417FB0 */ void RegisterObjectAtSlot(CGameView* entity, uchar slot);
	// !DECL 0x00417fb0 END
	// !DECL 0x00420550 BEGIN
	/* 420550 */ void InsertVampires();
	// !DECL 0x00420550 END
	// !DECL 0x004205a0 BEGIN
	/* 4205A0 */ void InsertPlayers();
	// !DECL 0x004205a0 END
	// !DECL 0x0041f5d0 BEGIN
	/* 41F5D0 */ void InsertOpponent(int color, int hits, int speed, int weapon);
	// !DECL 0x0041f5d0 END
	// !DECL 0x0041f350 BEGIN
	/* 41F350 */ void UpdateRoundState(CBulanek* actor);
	// !DECL 0x0041f350 END
	// !DECL 0x0041f500 BEGIN
	/* 41F500 */ void SpawnPlayer(uchar slot, int color, int hits, int speed, int weapon);
	// !DECL 0x0041f500 END
	// !DECL 0x00420530 BEGIN
	/* 420530 */ void SpawnPlayerAtSlot(uchar slot);
	// !DECL 0x00420530 END
	// !DECL 0x00417c80 BEGIN
	/* 417C80 */ void SetAmbientMode(int mode);
	// !DECL 0x00417c80 END
	// !DECL 0x004167e0 BEGIN
	/* 4167E0 */ void SendZoneEvent(DangerZoneNode* zone, bool entered);
	// !DECL 0x004167e0 END
	// !DECL 0x00417ce0 BEGIN
	/* 417CE0 */ void FreeDangerZones();
	// !DECL 0x00417ce0 END
	// !DECL 0x00417d20 BEGIN
	/* 417D20 */ void DispatchZoneTransition(uint slot, DangerZoneNode* zone, bool entered);
	// !DECL 0x00417d20 END
	// !DECL 0x00417dd0 BEGIN
	/* 417DD0 */ void UpdateZoneState(uint slot, bool inside, DangerZoneNode* zone, bool invisible);
	// !DECL 0x00417dd0 END
	// !DECL 0x00418260 BEGIN
	/* 418260 */ void FireBitmapEvent(CGameView* view, ushort eventId);
	// !DECL 0x00418260 END
	// !DECL 0x00418290 BEGIN
	/* 418290 */ int FireSlotPlacedEvent(uchar slot, uchar owner, uchar direction);
	// !DECL 0x00418290 END
	// !DECL 0x004182d0 BEGIN
	/* 4182D0 */ void FireSlotDisplacedEvent(uchar slot, uchar owner);
	// !DECL 0x004182d0 END
	// !DECL 0x00419e90 BEGIN
	/* 419E90 */ void CheckTraceAreasForEntity(DangerZoneNode* zone, uint slot, CDSRect* area, bool invisible);
	// !DECL 0x00419e90 END
	// !DECL 0x00419f70 BEGIN
	/* 419F70 */ void CheckTraceAreasForSlot(uint slot, DangerZoneNode* zone);
	// !DECL 0x00419f70 END
	// !DECL 0x00419fd0 BEGIN
	/* 419FD0 */ void UpdateTraceAreas(DangerZoneNode* zone);
	// !DECL 0x00419fd0 END
	// !DECL 0x0041b4a0 BEGIN
	/* 41B4A0 */ void ReleaseDangerZoneNode(DangerZoneNode* zone);
	// !DECL 0x0041b4a0 END
	// !DECL 0x0041f0c0 BEGIN
	/* 41F0C0 */ void TickPlayerCollisions(CBulanek* actor);
	// !DECL 0x0041f0c0 END
	// !DECL 0x00416830 BEGIN
	/* 416830 */ void SendScriptEvent(uchar slot, ushort message, uint first, uint second);
	// !DECL 0x00416830 END
	// !DECL 0x00417e40 BEGIN
	/* 417E40 */ bool IsPlayerSlotOccupied(uchar slot);
	// !DECL 0x00417e40 END
	// !DECL 0x00417e80 BEGIN
	/* 417E80 */ void ResolvePlayerHit(uchar slot, uchar owner, uchar direction, CDSImage::Point* coords, bool notify);
	// !DECL 0x00417e80 END
	// !DECL 0x00417f80 BEGIN
	/* 417F80 */ uchar GetWeaponKindAtSlot(uchar slot);
	// !DECL 0x00417f80 END
	// !DECL 0x0041a0f0 BEGIN
	/* 41A0F0 */ bool TryGetPlayerCoords(uchar slot, CDSImage::Point* coords);
	// !DECL 0x0041a0f0 END
	// !DECL 0x004180c0 BEGIN
	/* 4180C0 */ void OnRemoteReload(uchar slot);
	// !DECL 0x004180c0 END
	// !DECL 0x0041f010 BEGIN
	/* 41F010 */ void OnRemotePickup(uchar slot, uchar kind, uchar itemSlot);
	// !DECL 0x0041f010 END
	// !DECL 0x0041f030 BEGIN
	/* 41F030 */ void OnRemoteSpecialPickup(uchar slot);
	// !DECL 0x0041f030 END
	// !DECL 0x00420510 BEGIN
	/* 420510 */ void OnRemoteRespawn(uchar slot, uchar direction, const int* position);
	// !DECL 0x00420510 END
	// !DECL 0x00420a70 BEGIN
	/* 420A70 */ void OnRemotePrimaryAction(uchar slot);
	// !DECL 0x00420a70 END
    struct ShotOrigin { int x, y; };
    struct BulletFrameSet {
        uchar unknown00[8];
        CDSObject** images;
    };
	// !DECL 0x00418000 BEGIN
	/* 418000 */ void TriggerLevelScriptSound(uchar slot, int sound);
	// !DECL 0x00418000 END
	// !DECL 0x0041f230 BEGIN
	/* 41F230 */ void SpawnBulletAndPlaySound(const ShotOrigin& origin, uchar direction, uchar slot, uchar flags,
                                            const RECT* area, const BulletFrameSet* custom);
	// !DECL 0x0041f230 END
	// !DECL 0x00417f40 BEGIN
	/* 417F40 */ IDSImage* LookupBulletFrameStrip(uchar direction, const BulletFrameSet* custom, uchar kind);
	// !DECL 0x00417f40 END
	// !DECL 0x00418300 BEGIN
	/* 418300 */ CGameView* SpatialQuery(const CDSRect& proposed, const CDSRect& previous, CDSRect* overlap,
	                                     bool includePrevious, bool excludeFlagged);
	// !DECL 0x00418300 END
	// !DECL 0x004169a0 BEGIN
	/* 4169A0 */ void PostTeamScoreHudEvent(uchar team, uchar player, uchar value);
	// !DECL 0x004169a0 END
	// !DECL 0x00416a10 BEGIN
	/* 416A10 */ void PostOpposingHudEvent(uchar team, uchar player, uchar value);
	// !DECL 0x00416a10 END
	// !DECL 0x00416810 BEGIN
	/* 416810 */ CGameView* CGaming_GetObjectAtSlotSafe(uchar slot);
	// !DECL 0x00416810 END
	// !DECL 0x00416860 BEGIN
	/* 416860 */ virtual bool CDSView_OnKeyDown(uchar key, bool systemKey);
	// !DECL 0x00416860 END
	// !DECL 0x004168a0 BEGIN
	/* 4168A0 */ virtual bool CDSView_OnKeyUp(uchar key, bool systemKey);
	// !DECL 0x004168a0 END
	// !DECL 0x004168d0 BEGIN
	/* 4168D0 */ CGameView* CGaming_GetObjectAtSlotUnchecked(uchar slot);
	// !DECL 0x004168d0 END
	// !DECL 0x004168e0 BEGIN
	/* 4168E0 */ bool CGaming_IsRoundEndTransitionComplete();
	// !DECL 0x004168e0 END
	// !DECL 0x004168f0 BEGIN
	/* 4168F0 */ void PostRespawnForDeadPlayer();
	// !DECL 0x004168f0 END
	// !DECL 0x00416940 BEGIN
	/* 416940 */ int CGaming_CountActiveEntities();
	// !DECL 0x00416940 END
	// !DECL 0x00416970 BEGIN
	/* 416970 */ int CountScriptOpponents();
	// !DECL 0x00416970 END
	// !DECL 0x00419ca0 BEGIN
	/* 419CA0 */ void UnregisterAndRemoveObject(CGameView* entity);
	// !DECL 0x00419ca0 END
	// !DECL 0x00419d20 BEGIN
	/* 419D20 */ void ClearAllEntities();
	// !DECL 0x00419d20 END
	// !DECL 0x00419e40 BEGIN
	/* 419E40 */ void RemovePickups();
	// !DECL 0x00419e40 END
	// !DECL 0x0041a270 BEGIN
	/* 41A270 */ void ReleasePickup(CAnim*& pickup);
	// !DECL 0x0041a270 END
	// !DECL 0x0041a2a0 BEGIN
	/* 41A2A0 */ void RemoveExpiredShots();
	// !DECL 0x0041a2a0 END
	// !DECL 0x0041ab70 BEGIN
	/* 41AB70 */ CGaming();
	// !DECL 0x0041ab70 END
	// !DECL 0x0041aca0 BEGIN
	/* 41ACA0 */ virtual ClassRegEntry* GetObjectClassTable();
	// !DECL 0x0041aca0 END
	// !DECL 0x0041acb0 BEGIN
	// Generated by VC8 for the IDSStreamable destructor adjustment.
	// !DECL 0x0041acb0 END
	// !DECL 0x0041acc0 BEGIN
	// Generated by VC8 for the IDSUpdated destructor adjustment.
	// !DECL 0x0041acc0 END
	// !DECL 0x0041acd0 BEGIN
	// Generated by VC8 for the IDSEventHandler destructor adjustment.
	// !DECL 0x0041acd0 END
	// !DECL 0x0041ace0 BEGIN
	// Generated by VC8 for the IDSUserData destructor adjustment.
	// !DECL 0x0041ace0 END
	// !DECL 0x0041b3b0 BEGIN
	/* 41B3B0 */ void RemoveTeleportPoints(CBulanek* actor);
	// !DECL 0x0041b3b0 END
	// !DECL 0x0041b500 BEGIN
	/* 41B500 */ void ShowRandomPickup();
	// !DECL 0x0041b500 END
	// !DECL 0x0041b5a0 BEGIN
	/* 41B5A0 */ void RetestTraceAreasForEntity(CBulanek* actor);
	// !DECL 0x0041b5a0 END
	// !DECL 0x0041b620 BEGIN
	/* 41B620 */ void CollectPauseTimers(CDynPtrArray* entries);
	// !DECL 0x0041b620 END
	// !DECL 0x0041b850 BEGIN
	/* 41B850 */ virtual ~CGaming();
	// !DECL 0x0041b850 END
	// !DECL 0x0041bee0 BEGIN
	// Generated by VC8 for the scalar deleting destructor.
	// !DECL 0x0041bee0 END
	// !DECL 0x0041c140 BEGIN
	/* 41C140 */ virtual void OnShow(uchar shown);
	// !DECL 0x0041c140 END
	// !DECL 0x0041c290 BEGIN
	/* 41C290 */ void RunPreMatchModal();
	// !DECL 0x0041c290 END
	// !DECL 0x0041d5f0 BEGIN
	/* 41D5F0 */ virtual void CDSApp_RouteSyntheticCloseEvent(ushort message, uint first, uint second);
	// !DECL 0x0041d5f0 END
	// !DECL 0x0041e350 BEGIN
	/* 41E350 */ void SpawnRandomPickup();
	// !DECL 0x0041e350 END
    // !DECL 0x0041a0c0 BEGIN
    /* 41A0C0 */ void DestroyObjectAtSlot(uchar slot);
    // !DECL 0x0041a0c0 END

    // !DECL 0x0041d280 BEGIN
    /* 41D280 */ void PlaceWorldPickup(uchar kind, uchar slot, const CDSImage::Point& position);
    // !DECL 0x0041d280 END

    // !DECL 0x0041d2c0 BEGIN
    /* 41D2C0 */ void PlaceSpecialPickup(const CDSImage::Point& position);
    // !DECL 0x0041d2c0 END

    // !DECL 0x0041d240 BEGIN
    /* 41D240 */ CGameView* CreatePickup(uchar kind, uchar slot);
    // !DECL 0x0041d240 END
    // !DECL 0x0041e2c0 BEGIN
    /* 41E2C0 */ void SpawnPickupAndBroadcast(uchar kind);
    // !DECL 0x0041e2c0 END
	// !DECL 0x0041f050 BEGIN
	/* 41F050 */ virtual void OnTimer(uint index);
	// !DECL 0x0041f050 END
	// !DECL 0x00420480 BEGIN
	/* 420480 */ void RespawnPlayer(CBulanek* actor);
	// !DECL 0x00420480 END
	// !DECL 0x004206a0 BEGIN
	/* 4206A0 */ virtual void OnEvent(ushort message, uint first, uint second);
	// !DECL 0x004206a0 END

	// !DECL 0x004168c0 BEGIN
	/* 4168C0 */ void CGaming_SetEntityRegisterMode(uchar mode);
	// !DECL 0x004168c0 END
	// !DECL 0x004180e0 BEGIN
	/* 4180E0 */ void UpdateScoreHud(CBulanek* actor);
	// !DECL 0x004180e0 END
	// !DECL 0x004183d0 BEGIN
	/* 4183D0 */ int CExplosion_CollectEntitiesInBlastRect(const RECT* area, CGameView** hits, char excludeFlagged);
	// !DECL 0x004183d0 END
	// !DECL 0x004184a0 BEGIN
	/* 4184A0 */ void InsertEntityByDepth(CGameView* entity);
	// !DECL 0x004184a0 END
	// !DECL 0x0041a020 BEGIN
	/* 41A020 */ void OnPlayerCollectItem(CBulanek* actor, CGameView* item, uint kind);
	// !DECL 0x0041a020 END
	// !DECL 0x0041a140 BEGIN
	/* 41A140 */ void PlaceAtSafeLocation(CGameView* actor);
	// !DECL 0x0041a140 END
    // !DECL 0x0041b390 BEGIN
    /* 41B390 */ void RegisterEntity(CGameView* entity);
    // !DECL 0x0041b390 END
    // !DECL 0x0041cfb0 BEGIN
    /* 41CFB0 */ void CreateAnimation(CAnim** result, uint resourceId, bool registerEntity);
    // !DECL 0x0041cfb0 END
    // !DECL 0x0041d090 BEGIN
    /* 41D090 */ bool CreateTeleportPair(CBulanek* actor, int x, int y, bool force);
    // !DECL 0x0041d090 END
	// !DECL 0x0041a2f0 BEGIN
	/* 41A2F0 */ int CExplosion_CollectLandminesInBlastRect(const RECT* area, CGameView** hits);
	// !DECL 0x0041a2f0 END
	// !DECL 0x0041a390 BEGIN
	/* 41A390 */ void CGaming_AddEntity(CGameView* entity, uchar slot);
	// !DECL 0x0041a390 END
	// !DECL 0x0041b420 BEGIN
	/* 41B420 */ DangerZoneNode* AppendDangerZoneNode(uint id, const CDSRect* area, uint flags, CGameView* owner);
	// !DECL 0x0041b420 END
	// !DECL 0x0041b6d0 BEGIN
	/* 41B6D0 */ void LoadBackgroundMusic(const CDsString& path);
	// !DECL 0x0041b6d0 END
	// !DECL 0x0041ba60 BEGIN
	/* 41BA60 */ void SetMusicAndSoundBank(uint music, uint bank);
	// !DECL 0x0041ba60 END
	// !DECL 0x0041ff90 BEGIN
	/* 41FF90 */ explicit CGaming(CGame* owner);
	// !DECL 0x0041ff90 END
};

STATIC_ASSERT(sizeof(CGaming) == 0x36c);
#endif
