#pragma once

#include "CDSVideoPlayer.h"
#include "ODSImage.h"
#include "CGaming.h"
#include "GameEvent.h"

class CWeapon : public CDSObject, public ODSImage {
    friend class CBulanek;
    CDSVideoPlayer player;
    CDSImage::RasterRef currentImage;
    CBulanek* owner;
    CGaming* gaming;
    CDSImage::Point origin;
    uchar kind;
    CDSImage::RasterRef weaponIcon;
    CDSImage::RasterRef ammoIcon;

    static void SetMuzzlePosition(CGaming::ShotOrigin& muzzle, const CDSView* shooter,
                                  const int (&offsets)[GameDirection::Count][2], uchar direction) {
        const int offsetY = offsets[direction][1];
        const int x = shooter->GetBounds().left + offsets[direction][0];
        const CDSRect& area = shooter->GetBounds();
        muzzle.x = x;
        muzzle.y = area.top + offsetY;
    }
public:
    enum { ClassId = 0x7eb };
    enum ImageResource {
        PistolIcon = 0x100ac, ShotgunIcon = 0x100a9, MineIcon = 0x100aa,
        DetonatorIcon = 0x100ab, MachineGunIcon = 0x100a8, RocketLauncherIcon = 0x100a7,
        PistolRound = 0x1006c, ShotgunShell = 0x100a0, MineRound = 0x100a3,
        MachineGunRound = 0x100a2, RocketRound = 0x100a1
    };
    enum Sound {
        Silent = -1, MinePickup = 0, Explosion = 1, MachineGunPickup = 2,
        MachineGunFire = 3, MachineGunEnd = 4, RocketPickup = 5, RocketFire = 7,
        ShotgunFire = 13, ShotgunPickup = 15, PistolEmpty = 19, PistolFire = 21
    };
    enum Kind { Pistol, Shotgun, Mine, Detonator, MachineGun, RocketLauncher, KindCount, FromPickup = 0xff };

    uchar GetKind() const { return kind; }
    bool IsIdle() { return player.IsSuspended(); }
    CDSImage::Raster* GetWeaponIcon() const { return weaponIcon; }
    CDSImage::Raster* GetAmmoIcon() const { return ammoIcon; }

    virtual CDSObject* GetOwner() { return this; }
    virtual void ReleaseObject();
    void BeginMinePlacement();
    void BeginProjectileLaunch();
    void PlaySound(int sound);
    void SetFacing(uchar direction);
    virtual void OnRegions(CDSImage::Raster* image, int count, const CDSImage::Region* regions);
    void StartBurst();
    CWeapon();
    static void* __cdecl CreateObject();
    virtual ClassRegEntry* GetObjectClassTable();
    virtual void OnDirty(CDSImage::Raster* image, const RECT* areas, uint count);
    virtual ~CWeapon();
    virtual void OnTrackSwitch(IDSImage* image, IDSImage* replacement);
    virtual void OnFrameTime(CDSImage::Raster* image, ushort time);

    void SetImage(CDSImage::Raster* newImage);
    CWeapon(CBulanek* owner, uchar kind, uchar direction);
    void DetonatePlayerMines();
    void FirePistol();
    void FireShotgun();
    void DispatchAction();
};
STATIC_ASSERT(sizeof(CWeapon) == 0x70);
