#pragma once

#include "CGameView.h"
#include "CDSVideoPlayer.h"
#include "ODSImage.h"
#include "CWeapon.h"

class CDSAudioPlayer;
class CDeath2;
class CDeath;
class CGame;
class CGaming;
struct DangerZoneNode;

class CBulanek : public CGameView, public IDSUpdated, public ODSImage {
    static CDSInterfaceLink updatedLink;

    friend class CGaming;

public:
    enum { ClassId = 0x7ec };
    static ClassRegEntry classInfo;
    enum Timer { ReloadTimer, FireTimer, TeleportTimer, WanderTimer, AimTimer, FadeTimer, TimerCount };
    enum { RandomColor = -1, ReloadSteps = 16, FullOpacityPercent = 100, NormalSpeedPercent = 100 };
    enum { PlayerMask = (1 << GameSlot::PlayerCount) - 1 };

    uchar GetColor() const { return color; }
    int GetFacing() const { return player.CurrentTrack(); }
    const CWeapon* GetWeapon() const { return weapon; }
    uchar GetReloadProgress() const { return reloadProgress; }
    bool HoldsSpecialPickup() const { return holdsSpecialPickup; }
    void DropSpecialPickup() { holdsSpecialPickup = false; }
    bool IsScriptOpponentSlot() const {
        return slot >= GameSlot::Opponent && slot < GameSlot::Opponent + GameSlot::PlayerCount;
    }
    bool IsVampireSlot() const {
        return slot >= GameSlot::Vampire && slot < GameSlot::Vampire + GameSlot::PlayerCount;
    }

    virtual CDSObject* GetOwner() { return this; }
    virtual void ReleaseObject() { delete this; }
    virtual void OnTrackSwitch(IDSImage*, IDSImage*) {}
    void SyncWeaponFrame();
    bool IsSpecialSlot() const;
    void FinishTeleport();
    void CollectBonus(GameBonus::Kind kind);
    CWeapon::Kind GetActiveWeaponKind() const;
    uchar GetAmmoForKind(uchar kind) const;
    bool HasReachedDeathLimit() const;
    uint GetSpawnQuipSlot() const;
    uint GetDelayedQuipSlot() const;
    uint GetHitQuipSlot() const;
    void GetAnimationAnchor(CDSImage::Point* result) const;
    void RefreshHudWeaponStrip();
    bool IsLocalPlayer() const;
    void ArmTeleportTimer();
    void ArmSpecialSlotTimers();
    virtual void OnShow(bool shown);
    uchar GetCurrentWeaponAmmo() const;
    void CopyCollisionRectLocal(RECT* rect) const;
    RECT* OffsetCollisionRectByFacing(const RECT* origin, RECT* rect, int direction) const;
    bool CanDispatchPlayerAction(int action, bool pressed) const;
    void DecrementWeaponAmmo();
    void ReloadPistol();
    virtual bool AdaptDisplayRect(CDSRect* rect);
    virtual void Render();
    virtual void OnMove(CDSImage::Raster* image, const CDSImage::Point* delta);
    virtual void OnRegions(CDSImage::Raster* image, int count, const CDSImage::Region* regions);
    void SnapPositionToFacingAxis();
    static void PlayPickupSound(CWeapon::Kind kind, const RECT* bounds);
    CBulanek();
    static void* __cdecl CreateObject();
    virtual ClassRegEntry* GetObjectClassTable();
    bool CheckSlotCollision(uchar targetSlot, int direction);
    bool CheckSlotMaskCollisions(uint mask, int direction);
    virtual int GetDrawDepth() const;
    virtual RECT* GetWorldCollisionRect(RECT* rect) const;
    void ClampMoveRectByCollision(const CDSRect& previous, CDSRect& proposed, CDSRect& hitbox,
                                  const CDSRect& previousHitbox);
    bool SetFacingTrack(int direction, bool play);
    virtual ~CBulanek();
    virtual void QueuePlayback(CDynPtrArray* entries);
    bool StepMovementAndCollision();
    virtual void OnDirty(CDSImage::Raster* image, const RECT* areas, uint count);
    enum { RandomDestination = -1 };
    bool TeleportTo(int x, int y, bool force);
    bool Teleport() { return TeleportTo(RandomDestination, RandomDestination, false); }
    void EquipWeapon(CWeapon::Kind kind);
    void ApplyPickup(uchar kind, uchar itemSlot);
    void CycleWeaponPickup();
    void SyncWeaponFromSpawner();
    void Respawn(bool remote, uchar direction, const CDSImage::Point* position);
    void OnDeath(uchar attacker, uchar flags);
    virtual void SetBounds(CDSRect* rect);
    void UpdateFacingAxisAfterTeleport();
    void TriggerPrimaryActionAndBroadcast();
    void ApplyAction(int action, bool pressed);
    void TryBotRandomAction();
    virtual void OnTimer(uint index);
    virtual void OnEvent(ushort message, uint first, uint second);
    static void ReleaseAudioPlayerRef(CDSAudioPlayer*& sound);

    CBulanek(CGame* session, uchar playerSlot, CGaming* arena, int direction, int teamColor, int hits,
             int speedPercent, int weaponKind);

private:
    int facingAxis;
    CDSVideoPlayer player;
    CDSImage::RasterRef image;
    CGame* game;
    CWeapon* weapon;
    CDeath* death;
    CDeath2* risingGhost;
    CDSImage::Point origin;
    CDSImage::Point collisionOffset;
    CDSImage::Point weaponOffset;
    uchar ammo[CWeapon::KindCount];
    uchar reloadProgress;
    uchar color;
    uchar quipIndex;
    int score;
    uint scoreBySlot[GameSlot::PlayerCount];
    int deathCount;
    int opacity;
    uchar lastAttacker;
    int previousFacing;
    CDSImage::Point previousBodyOrigin;
    CDSImage::Point previousWeaponOrigin;
    CDSImage::Point movement;
    CDSImage::Raster* previousWeaponImage;
    bool updatingWeapon;
    uchar reserved;
    bool teleporting;
    bool holdsSpecialPickup;
    CDSAudioPlayer* deathSound;
    CDSAudioPlayer* hitQuip;
    CDSAudioPlayer* delayedQuip;
    DangerZoneNode* zones[GameDirection::Count];
    DangerZoneNode* trackedZone;
    int hitsRemaining;
    int maxHits;
    int speedPercent;
    bool invisible;
    bool unlimitedAmmo;
    bool invulnerable;

    enum { ReactionDelayMs = 200, AimIntervalMs = 2000 };
    double ScaledDelayMs(double delayMs) const {
        return 1.0 / (speedPercent / static_cast<double>(NormalSpeedPercent)) * delayMs;
    }

    bool HasAimZones() const { return zones[GameDirection::Left] != NULL; }

    bool IsBotSlot() const {
        return slot > GameSlot::LastPlayer && !IsVampireSlot() && !IsScriptOpponentSlot();
    }
};
C_ASSERT(sizeof(CBulanek) == 0x19c);
