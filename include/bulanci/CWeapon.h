#ifndef BULANCI_CWEAPON_H
#define BULANCI_CWEAPON_H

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
    enum Kind { Pistol, Shotgun, Mine, Detonator, MachineGun, RocketLauncher, KindCount };

    uchar GetKind() const { return kind; }
    CDSImage::Raster* GetWeaponIcon() const { return weaponIcon; }
    CDSImage::Raster* GetAmmoIcon() const { return ammoIcon; }

    virtual CDSObject* GetOwner() { return this; }
    // !DECL 0x00416750 BEGIN
    virtual void ReleaseObject();
    // !DECL 0x00416750 END
    // !DECL 0x00416780 BEGIN
    void BeginMinePlacement();
    void BeginProjectileLaunch();
    // !DECL 0x00416780 END
    // !DECL 0x004179a0 BEGIN
    void PlaySound(int sound);
    // !DECL 0x004179a0 END
    // !DECL 0x004179e0 BEGIN
    void SetFacing(uchar direction);
    // !DECL 0x004179e0 END
    // !DECL 0x00417a00 BEGIN
    virtual void OnRegions(CDSImage::Raster* image, int count, const CDSImage::Region* regions);
    // !DECL 0x00417a00 END
    // !DECL 0x00417a20 BEGIN
    void StartBurst();
    // !DECL 0x00417a20 END
    // !DECL 0x00418ef0 BEGIN
    CWeapon();
    // !DECL 0x00418ef0 END
    // !DECL 0x0041a710 BEGIN
    static void* __cdecl CreateObject();
    // !DECL 0x0041a710 END
    // !DECL 0x00418f60 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x00418f60 END
    // !DECL 0x0041bf70 BEGIN
    virtual void OnDirty(CDSImage::Raster* image, const RECT* areas, uint count);
    // !DECL 0x0041bf70 END
    // !DECL 0x0041c550 BEGIN
    virtual ~CWeapon();
    // !DECL 0x0041c550 END
    // !DECL 0x0041c600 BEGIN
    virtual void OnTrackSwitch(IDSImage* image, IDSImage* replacement);
    // !DECL 0x0041c600 END
    // !DECL 0x0041dae0 BEGIN
    // !DECL 0x0041dae0 END
    // !DECL 0x004212b0 BEGIN
    virtual void OnFrameTime(CDSImage::Raster* image, ushort time);
    // !DECL 0x004212b0 END

    // !DECL 0x0041bf80 BEGIN
    void SetImage(CDSImage::Raster* newImage);
    // !DECL 0x0041bf80 END
    // !DECL 0x0041dbc0 BEGIN
    CWeapon(CBulanek* owner, uchar kind, uchar direction);
    // !DECL 0x0041dbc0 END
    // !DECL 0x0041ed60 BEGIN
    void DetonatePlayerMines();
    // !DECL 0x0041ed60 END
    // !DECL 0x0041fce0 BEGIN
    void FirePistol();
    // !DECL 0x0041fce0 END
    // !DECL 0x0041fdf0 BEGIN
    void FireShotgun();
    // !DECL 0x0041fdf0 END
    // !DECL 0x00420650 BEGIN
    void DispatchAction();
    // !DECL 0x00420650 END
};
STATIC_ASSERT(sizeof(CWeapon) == 0x70);

#endif
