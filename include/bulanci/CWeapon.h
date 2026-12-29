#pragma once

#include "CDSVideoPlayer.h"
#include "ODSImage.h"
#include "CDSView.h"
#include "GameEvent.h"
#include "GameSample.h"

class CBulanek;
class CGaming;

class CWeapon : public CDSObject, public ODSImage {
public:
    enum Kind : uchar {
        Pistol, Shotgun, Mine, Detonator, MachineGun, RocketLauncher, KindCount, FromPickup = 0xff
    };

private:
    static const POINT pistolMuzzleOffsets[GameDirection::Count];
    static const POINT shotgunMuzzleOffsets[GameDirection::Count];
    static const POINT rocketMuzzleOffsets[GameDirection::Count];
    static const POINT machineGunMuzzleOffsets[GameDirection::Count];

    friend class CBulanek;
    CDSVideoPlayer player;
    CDSImage::RasterRef currentImage;
    CBulanek* owner;
    CGaming* gaming;
    CDSImage::Point frameAnchor;
    Kind kind;
    CDSImage::RasterRef weaponIcon;
    CDSImage::RasterRef ammoIcon;

    static void SetMuzzlePosition(POINT& muzzle, const CDSView* shooter,
                                  const POINT (&offsets)[GameDirection::Count], uchar direction) {
        const int offsetY = offsets[direction].y;
        const int x = shooter->GetBounds().left + offsets[direction].x;
        const CDSRect& area = shooter->GetBounds();
        muzzle.x = x;
        muzzle.y = area.top + offsetY;
    }

public:
    enum { ClassId = 0x7eb };
    static ClassRegEntry classInfo;
    enum Sound {
        Silent = -1, MinePickup = 0, Explosion = 1, MachineGunPickup = 2,
        MachineGunFire = 3, MachineGunEnd = 4, RocketPickup = 5, RocketFire = 7,
        ShotgunFire = GameSample::ShotgunFire, ShotgunPickup = GameSample::ShotgunPickup,
        PistolEmpty = GameSample::PistolEmpty, PistolFire = GameSample::PistolFire
    };

    Kind GetKind() const { return kind; }
    bool IsIdle() { return player.IsSuspended(); }
    CDSImage::Raster* GetWeaponIcon() const { return weaponIcon; }
    CDSImage::Raster* GetAmmoIcon() const { return ammoIcon; }

    virtual CDSObject* GetOwner() { return this; }
    virtual void ReleaseObject();
    void BeginMinePlacement();
    void BeginProjectileLaunch();
    void PlaySound(Sound sound);
    void SetFacing(uchar direction);
    virtual void OnRegions(CDSImage::Raster* image, int count, const CDSImage::Region* regions);
    void StartBurst();
    CWeapon();
    static void* __cdecl CreateObject();
    virtual ClassRegEntry* GetObjectClassTable();
    virtual void OnDirty(CDSImage::Raster* image, const RECT* areas, uint count);
    virtual ~CWeapon();
    virtual void OnTrackSwitch(IDSImage* image, IDSImage* replacement);
    virtual void OnFrameMarker(CDSImage::Raster* image, ushort marker);

    void SetImage(CDSImage::Raster* newImage);
    CWeapon(CBulanek* owner, Kind kind, uchar direction);
    void DetonatePlayerMines();
    void FirePistol();
    void FireShotgun();
    void DispatchAction();
};
C_ASSERT(sizeof(CWeapon) == 0x70);
