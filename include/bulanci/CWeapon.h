#ifndef _C_WEAPON
#define _C_WEAPON

#include "CDSVideoPlayer.h"
#include "ODSImage.h"

// src: RTTI 481EEC and 481ED4 identify CDSObject and ODSImage.
class CWeapon : public CDSObject::VirtualBase, public ODSImage {
	friend class CBulanek;
	CDSVideoPlayer player;
	CDSImage::RasterRef currentImage;
	CBulanek* owner;
	CGaming* gaming;
	CDSImage::Point origin;
	uchar kind;
	uchar unknown65[3];
	CDSObject* resources[2];

public:
	// !DECL 0x00416750 BEGIN
	/* 416750 */ virtual void ReleaseObject();
	// !DECL 0x00416750 END
	// !DECL 0x004179a0 BEGIN
	/* 4179A0 */ void PlaySound(int sound);
	// !DECL 0x004179a0 END
	// !DECL 0x004179e0 BEGIN
	/* 4179E0 */ void SetFacing(uchar direction);
	// !DECL 0x004179e0 END
	// !DECL 0x00417a00 BEGIN
	/* 417A00 */ virtual void OnRegions(CDSImage::Raster* image, int count, const CDSImage::Region* regions);
	// !DECL 0x00417a00 END
	// !DECL 0x00418f60 BEGIN
	/* 418F60 */ virtual char** GetObjectClassTable();
	// !DECL 0x00418f60 END
	// !DECL 0x0041bf70 BEGIN
	/* 41BF70 */ virtual void OnDirty(CDSImage::Raster* image, const RECT* areas, uint count);
	// !DECL 0x0041bf70 END
	// !DECL 0x0041c550 BEGIN
	/* 41C550 */ void CWeapon_dtor();
	// !DECL 0x0041c550 END
	// !DECL 0x0041c600 BEGIN
	/* 41C600 */ virtual void OnTrackSwitch(CDSImage::Raster* image, void* track);
	// !DECL 0x0041c600 END
	// !DECL 0x0041dae0 BEGIN
	/* 41DAE0 */ void* CWeapon_ScalarDeletingDtor(uchar flags);
	// !DECL 0x0041dae0 END
	// !DECL 0x004212b0 BEGIN
	/* 4212B0 */ virtual void OnFrameTime(CDSImage::Raster* image, uint time);
	// !DECL 0x004212b0 END

	// !DECL 0x0041bf80 BEGIN
	/* 41BF80 */ void SetImage(CDSImage::Raster* newImage);
	// !DECL 0x0041bf80 END
	// !DECL 0x0041dbc0 BEGIN
	/* 41DBC0 */ void CWeapon_ctor(CBulanek* owner, uchar kind, uchar direction);
	// !DECL 0x0041dbc0 END
	// !DECL 0x0041fce0 BEGIN
	/* 41FCE0 */ void CWeapon_FirePistol();
	// !DECL 0x0041fce0 END
};
// 41EAEA allocates the weapon before calling 41DBC0.
STATIC_ASSERT(sizeof(CWeapon) == 0x70);

#endif
