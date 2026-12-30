#pragma once

#include "CGameView.h"
#include "CDSVideoPlayer.h"
#include "ODSImage.h"
#include "CWeapon.h"
#include "PlayerColor.h"

class CDSAudioPlayer;
class CDeath2;
class CDeath;
class CGame;
class CGaming;
struct TraceArea;

class CBulanek : public CGameView, public IDSUpdated, public ODSImage {
    static CDSInterfaceLink updatedLink;

    friend class CGaming;

public:
    DS_DECLARE_CLASS(CBulanek);
    enum Timer { ReloadTimer, FireTimer, BotTeleportTimer, WanderTimer, AimTimer, FadeTimer, TimerCount };
    enum { RandomColor = PlayerColor::Random, ReloadSteps = 16, FullOpacityPercent = 100, NormalSpeedPercent = 100 };

    uchar GetColor() const { return color; }
    int GetFacing() const { return player.CurrentTrack(); }
    const CWeapon* GetWeapon() const { return weapon; }
    uchar GetReloadProgress() const { return reloadProgress; }
    bool HoldsShotgunPickup() const { return holdsShotgunPickup; }
    void DropShotgunPickup() { holdsShotgunPickup = false; }
    bool IsScriptOpponentSlot() const {
        return slot >= GameSlot::Opponent && slot < GameSlot::OpponentEnd;
    }
    bool IsVampireSlot() const {
        return slot >= GameSlot::Vampire && slot < GameSlot::Opponent;
    }
    bool IsRoamingSlot() const { return IsVampireSlot() || IsScriptOpponentSlot(); }
    bool IsBot() const { return IsBotSlot(slot); }

    virtual CDSObject* GetOwner() { return this; }
    virtual void ReleaseObject() { delete this; }
    virtual void OnTrackSwitch(IDSImage*, IDSImage*) {}
    void SyncWeaponFrame();
    bool IsRoamingOpponent() const;
    void FinishTeleport();
    void CollectBonus(GameBonus::Kind kind);
    CWeapon::Kind GetActiveWeaponKind() const;
    uchar GetAmmoForKind(uchar kind) const;
    bool HasReachedDeathLimit() const;
    uint GetSpawnQuipSlot() const;
    uint GetVictimQuipSlot() const;
    uint GetAttackerQuipSlot() const;
    void GetAnimationAnchor(CDSImage::Point* result) const;
    void RefreshHudWeaponStrip();
    bool IsLocalPlayer() const;
    void ArmBotTeleportTimer();
    void ArmRoamingTimers();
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
    bool HasLineOfFireTo(uchar targetSlot, int direction);
    bool HasTargetInLineOfFire(uint mask, int direction);
    virtual int GetDrawDepth() const;
    virtual RECT* GetWorldCollisionRect(RECT* rect) const;
    void ClampMoveRectByCollision(const CDSRect& previous, CDSRect& proposed, CDSRect& hitbox,
                                  const CDSRect& previousHitbox);
    bool SetFacingTrack(int direction, bool walk);
    virtual ~CBulanek();
    virtual void QueuePlayback(CDynPtrArray* entries);
    bool StepMovementAndCollision();
    virtual void OnDirty(CDSImage::Raster* image, const RECT* areas, uint count);
    enum { RandomDestination = -1 };
    bool TeleportTo(int x, int y, bool allowOccupied);
    bool Teleport() { return TeleportTo(RandomDestination, RandomDestination, false); }
    void EquipWeapon(CWeapon::Kind kind);
    void ApplyPickup(uchar kind, uchar itemSlot);
    void CycleWeapon();
    void EquipBestAvailableWeapon();
    void Respawn(bool remote, uchar direction, const CDSImage::Point* position);
    void OnDeath(uchar attacker, uchar flags);
    virtual void SetBounds(CDSRect* rect);
    void UpdateFacingAxisAfterTeleport();
    void TriggerPrimaryActionAndBroadcast();
    void ApplyAction(int action, bool pressed);
    void Wander();
    virtual void OnTimer(uint index);
    virtual void OnEvent(ushort message, uint first, uint second);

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
    CDSImage::Point frameAnchor;
    CDSImage::Point bodyOffset;
    CDSImage::Point weaponOffset;
    uchar ammo[CWeapon::KindCount];
    uchar reloadProgress;
    uchar color;
    uchar quipIndex;
    int kills;
    uint killsByVictim[GameSlot::PlayerCount];
    int deathCount;
    int opacity;
    uchar pendingAttackerSlot;
    int previousFacing;
    CDSImage::Point reservedPoint;
    CDSImage::Point previousWeaponAnchor;
    CDSImage::Point pendingMovement;
    CDSImage::Raster* previousWeaponImage;
    bool changingWeaponFacing;
    uchar reservedByte;
    bool teleporting;
    bool holdsShotgunPickup;
    CDSAudioPlayer* deathSound;
    CDSAudioPlayer* attackerQuip;
    CDSAudioPlayer* victimQuip;
    TraceArea* aimZones[GameDirection::Count];
    TraceArea* activeAimZone;
    int hitsRemaining;
    int maxHits;
    int speedPercent;
    bool invisible;
    bool unlimitedAmmo;
    bool invulnerable;

    enum { ReactionDelayMs = 200, AimIntervalMs = 2000 };
    enum { MinTeleportSeconds = 5, MaxTeleportSeconds = 15, MinWanderSeconds = 1, MaxWanderSeconds = 10 };
    double ScaledDelayMs(double delayMs) const {
        return 1.0 / (speedPercent / static_cast<double>(NormalSpeedPercent)) * delayMs;
    }

    bool HasAimZones() const { return aimZones[GameDirection::Left] != NULL; }
    void RegisterRoamingTimers();
    void SendMovementState(uchar state);
    void StopWalking();
    void SetFacingAxis(const RECT& rect, int direction) {
        if (direction >= GameDirection::Up)
            facingAxis = rect.left;
        else
            facingAxis = rect.top;
    }

    static bool IsBotSlot(uchar playerSlot) { return playerSlot > GameSlot::LastPlayer; }
    bool IsTrainingBot() const { return IsBot() && !IsRoamingSlot(); }
};
C_ASSERT(sizeof(CBulanek) == 0x19c);
