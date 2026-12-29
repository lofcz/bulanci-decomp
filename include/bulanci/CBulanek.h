#ifndef BULANCI_CBULANEK_H
#define BULANCI_CBULANEK_H

#include "CGameView.h"
#include "CDSVideoPlayer.h"
#include "ODSImage.h"
#include "CWeapon.h"

struct DangerZoneNode;

class CBulanek : public CGameView, public IDSUpdated, public ODSImage {
    friend class CWeapon;
    friend class CGaming;

public:
    enum { ClassId = 0x7ec };
    enum Timer { ReloadTimer, FireTimer, TeleportTimer, WanderTimer, AimTimer, FadeTimer, TimerCount };
    enum { ReloadSteps = 16, FullOpacityPercent = 100, NormalSpeedPercent = 100 };

    uchar GetColor() const { return color; }
    int GetFacing() const { return player.CurrentTrack(); }
    const CWeapon* GetWeapon() const { return weapon; }
    uchar GetReloadProgress() const { return reloadProgress; }
    bool IsVampireSlot() const {
        return slot >= GameSlot::Vampire && slot < GameSlot::Vampire + GameSlot::PlayerCount;
    }

    virtual CDSObject* GetOwner() { return this; }
    virtual void ReleaseObject() { delete this; }
    virtual void OnTrackSwitch(IDSImage*, IDSImage*) {}
    // !DECL 0x0041bf00 BEGIN
    void CBulanek_SyncWeaponWalkFromTrack();
    // !DECL 0x0041bf00 END
    // !DECL 0x00416490 BEGIN
    bool IsSpecialSlot() const;
    // !DECL 0x00416490 END
    // !DECL 0x004165d0 BEGIN
    void FinishTeleport();
    // !DECL 0x004165d0 END
    // !DECL 0x00416610 BEGIN
    void SendTeamScoreOnCollect(uint kind);
    // !DECL 0x00416610 END
    // !DECL 0x00416630 BEGIN
    uchar GetActiveWeaponKind() const;
    // !DECL 0x00416630 END
    // !DECL 0x00416640 BEGIN
    uchar GetAmmoForKind(uchar kind) const;
    // !DECL 0x00416640 END
    // !DECL 0x00416650 BEGIN
    bool HasReachedDeathLimit() const;
    // !DECL 0x00416650 END
    // !DECL 0x00416670 BEGIN
    uint GetSpawnQuipSlot() const;
    // !DECL 0x00416670 END
    // !DECL 0x00416690 BEGIN
    uint GetDelayedQuipSlot() const;
    // !DECL 0x00416690 END
    // !DECL 0x004166b0 BEGIN
    uint GetHitQuipSlot() const;
    // !DECL 0x004166b0 END
    // !DECL 0x004166d0 BEGIN
    void GetAnimationAnchor(CDSImage::Point* result) const;
    // !DECL 0x004166d0 END
    // !DECL 0x00416700 BEGIN
    void RefreshHudWeaponStrip();
    // !DECL 0x00416700 END
    // !DECL 0x00416720 BEGIN
    bool IsLocalPlayer() const;
    // !DECL 0x00416720 END
    // !DECL 0x00417260 BEGIN
    void ArmTeleportTimer();
    // !DECL 0x00417260 END
    // !DECL 0x004172d0 BEGIN
    void ArmSpecialSlotTimers();
    // !DECL 0x004172d0 END
    // !DECL 0x00417380 BEGIN
    virtual void OnShow(uchar shown);
    // !DECL 0x00417380 END
    // !DECL 0x004173f0 BEGIN
    uchar GetCurrentWeaponAmmo() const;
    // !DECL 0x004173f0 END
    // !DECL 0x00417410 BEGIN
    void CopyCollisionRectLocal(RECT* rect) const;
    // !DECL 0x00417410 END
    // !DECL 0x00417460 BEGIN
    RECT* OffsetCollisionRectByFacing(const RECT* origin, RECT* rect, int direction) const;
    // !DECL 0x00417460 END
    // !DECL 0x004174a0 BEGIN
    bool CanDispatchPlayerAction(int action, bool pressed) const;
    // !DECL 0x004174a0 END
    // !DECL 0x00417500 BEGIN
    void DecrementWeaponAmmo();
    // !DECL 0x00417500 END
    // !DECL 0x00417570 BEGIN
    void CBulanek_ResetAmmoAndPlayReload();
    // !DECL 0x00417570 END
    // !DECL 0x004175f0 BEGIN
    virtual bool AdaptDisplayRect(CDSRect* rect);
    // !DECL 0x004175f0 END
    // !DECL 0x00417640 BEGIN
    virtual void Render();
    // !DECL 0x00417640 END
    // !DECL 0x004178d0 BEGIN
    virtual void OnMove(CDSImage::Raster* image, const CDSImage::Point* delta);
    // !DECL 0x004178d0 END
    // !DECL 0x004178f0 BEGIN
    virtual void OnRegions(CDSImage::Raster* image, int count, const CDSImage::Region* regions);
    // !DECL 0x004178f0 END
    // !DECL 0x00417910 BEGIN
    void SnapPositionToFacingAxis();
    // !DECL 0x00417910 END
    // !DECL 0x004179c0 BEGIN
    static void PlayPickupSound(uchar kind, const RECT* bounds);
    // !DECL 0x004179c0 END
    // !DECL 0x00418d70 BEGIN
    CBulanek();
    // !DECL 0x00418d70 END
    // !DECL 0x0041a6a0 BEGIN
    static void* __cdecl CreateObject();
    // !DECL 0x0041a6a0 END
    // !DECL 0x00418e90 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x00418e90 END
    // !DECL 0x00418ea0 BEGIN
    // !DECL 0x00418ea0 END
    // !DECL 0x00418eb0 BEGIN
    // !DECL 0x00418eb0 END
    // !DECL 0x00418ec0 BEGIN
    // !DECL 0x00418ec0 END
    // !DECL 0x00418ee0 BEGIN
    // !DECL 0x00418ee0 END
    // !DECL 0x004192b0 BEGIN
    bool CheckSlotCollision(uchar targetSlot, int direction);
    // !DECL 0x004192b0 END
    // !DECL 0x004194b0 BEGIN
    bool CheckSlotMaskCollisions(uint mask, int direction);
    // !DECL 0x004194b0 END
    // !DECL 0x00419560 BEGIN
    virtual int GetSpatialBucketKey() const;
    // !DECL 0x00419560 END
    // !DECL 0x004195c0 BEGIN
    virtual RECT* GetWorldCollisionRect(RECT* rect) const;
    // !DECL 0x004195c0 END
    // !DECL 0x004195f0 BEGIN
    void ClampMoveRectByCollision(const CDSRect& previous, CDSRect& proposed,
        CDSRect& hitbox, const CDSRect& previousHitbox);
    // !DECL 0x004195f0 END
    // !DECL 0x004197b0 BEGIN
    bool SetFacingTrack(int direction, bool play);
    // !DECL 0x004197b0 END
    // !DECL 0x0041adb0 BEGIN
    virtual ~CBulanek();
    // !DECL 0x0041adb0 END
    // !DECL 0x0041aed0 BEGIN
    virtual void QueuePlayback(void* scheduler);
    // !DECL 0x0041aed0 END
    // !DECL 0x0041af70 BEGIN
    bool StepMovementAndCollision();
    // !DECL 0x0041af70 END
    // !DECL 0x0041b180 BEGIN
    virtual void OnDirty(CDSImage::Raster* image, const RECT* areas, uint count);
    // !DECL 0x0041b180 END
    // !DECL 0x0041bc20 BEGIN
    // !DECL 0x0041bc20 END
    // !DECL 0x0041db00 BEGIN
    bool TeleportTo(int x, int y, bool force);
    // !DECL 0x0041db00 END
    // !DECL 0x0041ea90 BEGIN
    void EquipWeapon(uchar kind);
    // !DECL 0x0041ea90 END
    // !DECL 0x0041eba0 BEGIN
    void ApplyPickup(uchar kind, uchar itemSlot);
    // !DECL 0x0041eba0 END
    // !DECL 0x0041eca0 BEGIN
    void CycleWeaponPickup();
    // !DECL 0x0041eca0 END
    // !DECL 0x0041ed10 BEGIN
    void SyncWeaponFromSpawner();
    // !DECL 0x0041ed10 END
    // !DECL 0x0041f770 BEGIN
    void Respawn(bool remote, uchar direction, const int* position);
    // !DECL 0x0041f770 END
    // !DECL 0x0041f900 BEGIN
    void OnDeath(uchar attacker, uchar flags);
    // !DECL 0x0041f900 END
    // !DECL 0x0041fb90 BEGIN
    virtual void CDSView_SetRect(CDSRect* rect);
    // !DECL 0x0041fb90 END
    // !DECL 0x0041fca0 BEGIN
    void UpdateFacingAxisAfterTeleport();
    // !DECL 0x0041fca0 END
    // !DECL 0x004208c0 BEGIN
    void TriggerPrimaryActionAndBroadcast();
    // !DECL 0x004208c0 END
    // !DECL 0x00420910 BEGIN
    void ApplyAction(int action, bool pressed);
    // !DECL 0x00420910 END
    // !DECL 0x00420a90 BEGIN
    void TryBotRandomAction();
    // !DECL 0x00420a90 END
    // !DECL 0x00420b30 BEGIN
    virtual void OnTimer(uint index);
    // !DECL 0x00420b30 END
    // !DECL 0x00420d40 BEGIN
    virtual void OnEvent(ushort message, uint first, uint second);
    // !DECL 0x00420d40 END
    // !DECL 0x00422470 BEGIN
    static void ReleaseAudioPlayerRef(CDSAudioPlayer*& sound);
    // !DECL 0x00422470 END

    // !DECL 0x0041e4b0 BEGIN
    CBulanek(CGame* session, uchar playerSlot, CGaming* arena, int direction,
        int teamColor, int hits, int speedPercent, int weaponKind);
    // !DECL 0x0041e4b0 END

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
    CDSImage::Point reservedPoint;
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
    int speed;
    bool invisible;
    bool unlimitedAmmo;
    bool invulnerable;

    uint ScaledDelayMs(double delayMs) const {
        return static_cast<uint>(1.0 / (speed / 100.0) * delayMs);
    }

    bool IsBotSlot() const {
        return slot > GameSlot::LastPlayer && !IsVampireSlot() && !IsScriptOpponentSlot();
    }
    bool IsScriptOpponentSlot() const {
        return slot >= GameSlot::Opponent && slot < GameSlot::Opponent + GameSlot::PlayerCount;
    }
};
STATIC_ASSERT(sizeof(CBulanek) == 0x19c);

#endif
