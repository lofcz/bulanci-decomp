#ifndef _C_BULANEK
#define _C_BULANEK

#include "CGameView.h"
#include "CDSVideoPlayer.h"
#include "ODSImage.h"

// src: RTTI 481E54 lists CGameView, IDSUpdated and ODSImage.
class CBulanek : public CGameView, public IDSUpdated, public ODSImage {
	friend class CWeapon;
public:
	// !DECL 0x0041bf00 BEGIN
	/* 41BF00 */ void CBulanek_SyncWeaponWalkFromTrack();
	// !DECL 0x0041bf00 END
	// !DECL 0x00412a40 BEGIN
	/* 412A40 */ uchar CGame_NetSendDamage_t0c(uchar param_1, uchar param_2);
	// !DECL 0x00412a40 END
	// !DECL 0x00412b10 BEGIN
	/* 412B10 */ uchar CGame_NetSendPlayerState_t0d(uchar param_1, uchar param_2, ushort* param_3);
	// !DECL 0x00412b10 END
	// !DECL 0x00412c40 BEGIN
	/* 412C40 */ uchar CGame_NetSendPlayerDie_t11(uchar param_1);
	// !DECL 0x00412c40 END
	// !DECL 0x00416490 BEGIN
	/* 416490 */ bool IsSpecialSlot() const;
	// !DECL 0x00416490 END
	// !DECL 0x00416630 BEGIN
	/* 416630 */ uchar GetActiveWeaponKind() const;
	// !DECL 0x00416630 END
	// !DECL 0x00416640 BEGIN
	/* 416640 */ uchar GetAmmoForKind(uchar kind) const;
	// !DECL 0x00416640 END
	// !DECL 0x00416650 BEGIN
	/* 416650 */ bool IsAliveForLastMan() const;
	// !DECL 0x00416650 END
	// !DECL 0x00416670 BEGIN
	/* 416670 */ uint GetSpawnQuipSlot() const;
	// !DECL 0x00416670 END
	// !DECL 0x00416690 BEGIN
	/* 416690 */ uint GetDelayedQuipSlot() const;
	// !DECL 0x00416690 END
	// !DECL 0x004166b0 BEGIN
	/* 4166B0 */ uint GetHitQuipSlot() const;
	// !DECL 0x004166b0 END
	// !DECL 0x00416700 BEGIN
	/* 416700 */ void RefreshHudWeaponStrip();
	// !DECL 0x00416700 END
	// !DECL 0x00416720 BEGIN
	/* 416720 */ bool IsLocalPlayer() const;
	// !DECL 0x00416720 END
	// !DECL 0x00416830 BEGIN
	/* 416830 */ uchar CBulanek_PostScriptEvent(uchar param_1, ushort param_2, uint param_3, uint param_4);
	// !DECL 0x00416830 END
	// !DECL 0x004172d0 BEGIN
	/* 4172D0 */ uchar CBulanek_ArmTournamentSchedulerDelays(int param_1);
	// !DECL 0x004172d0 END
	// !DECL 0x00417380 BEGIN
	/* 417380 */ uchar CBulanek_OnShow(char param_1);
	// !DECL 0x00417380 END
	// !DECL 0x004173f0 BEGIN
	/* 4173F0 */ uchar GetCurrentWeaponAmmo() const;
	// !DECL 0x004173f0 END
	// !DECL 0x00417410 BEGIN
	/* 417410 */ void CopyCollisionRectLocal(RECT* rect) const;
	// !DECL 0x00417410 END
	// !DECL 0x00417460 BEGIN
	/* 417460 */ RECT* OffsetCollisionRectByFacing(const RECT* origin, RECT* rect, int direction) const;
	// !DECL 0x00417460 END
	// !DECL 0x00417500 BEGIN
	/* 417500 */ void DecrementWeaponAmmo();
	// !DECL 0x00417500 END
	// !DECL 0x00417570 BEGIN
	/* 417570 */ void CBulanek_ResetAmmoAndPlayReload();
	// !DECL 0x00417570 END
	// !DECL 0x004175f0 BEGIN
	/* 4175F0 */ uchar CBulanek_AdaptDisplaySize(uint* param_1);
	// !DECL 0x004175f0 END
	// !DECL 0x00417640 BEGIN
	/* 417640 */ void CBulanek_Draw();
	// !DECL 0x00417640 END
	// !DECL 0x004178d0 BEGIN
	/* 4178D0 */ virtual void OnMove(CDSImage::Raster* image, const CDSImage::Point* delta);
	// !DECL 0x004178d0 END
	// !DECL 0x004178f0 BEGIN
	/* 4178F0 */ virtual void OnRegions(CDSImage::Raster* image, int count, const CDSImage::Region* regions);
	// !DECL 0x004178f0 END
	// !DECL 0x00417910 BEGIN
	/* 417910 */ void SnapPositionToFacingAxis();
	// !DECL 0x00417910 END
	// !DECL 0x00417e40 BEGIN
	/* 417E40 */ bool CGaming_IsPlayerSlotOccupied(uchar param_1);
	// !DECL 0x00417e40 END
	// !DECL 0x00417f80 BEGIN
	/* 417F80 */ uint CBulanek_GetKillerGenderByteAtSlot(uchar param_1);
	// !DECL 0x00417f80 END
	// !DECL 0x00418e90 BEGIN
	/* 418E90 */ virtual char** GetObjectClassTable();
	// !DECL 0x00418e90 END
	// !DECL 0x00418ea0 BEGIN
	/* 418EA0 */ uchar CBulanek_DtorScalar_thunk_Sub88(uchar param_1);
	// !DECL 0x00418ea0 END
	// !DECL 0x00418eb0 BEGIN
	/* 418EB0 */ uchar CBulanek_DtorScalar_thunk_Sub10(uchar param_1);
	// !DECL 0x00418eb0 END
	// !DECL 0x00418ec0 BEGIN
	/* 418EC0 */ uchar CBulanek_DtorScalar_thunk_Sub18(uchar param_1);
	// !DECL 0x00418ec0 END
	// !DECL 0x00418ee0 BEGIN
	/* 418EE0 */ uchar CBulanek_DtorScalar_thunk_Sub4(uchar param_1);
	// !DECL 0x00418ee0 END
	// !DECL 0x004192b0 BEGIN
	/* 4192B0 */ uint CBulanek_CheckSlotCollision(uchar param_1);
	// !DECL 0x004192b0 END
	// !DECL 0x004194b0 BEGIN
	/* 4194B0 */ uint CBulanek_TryApplyPickupMask(uint param_1, uint param_2);
	// !DECL 0x004194b0 END
	// !DECL 0x004194c7 BEGIN
	/* 4194C7 */ uint CBulanek_CheckSlotMaskCollisions(uint param_1, uint param_2, uint param_3);
	// !DECL 0x004194c7 END
	// !DECL 0x00419560 BEGIN
	/* 419560 */ virtual int GetSpatialBucketKey() const;
	// !DECL 0x00419560 END
	// !DECL 0x004195c0 BEGIN
	/* 4195C0 */ virtual RECT* GetWorldCollisionRect(RECT* rect) const;
	// !DECL 0x004195c0 END
	// !DECL 0x004195f0 BEGIN
	/* 4195F0 */ void ClampMoveRectByCollision(const RECT& previous, RECT& proposed, RECT& collision, const RECT& previousCollision);
	// !DECL 0x004195f0 END
	// !DECL 0x004197b0 BEGIN
	/* 4197B0 */ uint CBulanek_SetFacingTrack(int param_1, char param_2);
	// !DECL 0x004197b0 END
	// !DECL 0x0041adb0 BEGIN
	/* 41ADB0 */ uchar CBulanek_dtor(uint* param_1);
	// !DECL 0x0041adb0 END
	// !DECL 0x0041aed0 BEGIN
	/* 41AED0 */ uchar CBulanek_SchedulerTick(void* param_1);
	// !DECL 0x0041aed0 END
	// !DECL 0x0041af70 BEGIN
	/* 41AF70 */ bool StepMovementAndCollision();
	// !DECL 0x0041af70 END
	// !DECL 0x0041b180 BEGIN
	/* 41B180 */ virtual void OnDirty(CDSImage::Raster* image, const RECT* areas, uint count);
	// !DECL 0x0041b180 END
	// !DECL 0x0041bc20 BEGIN
	/* 41BC20 */ void* CBulanek_DtorScalar(uchar param_1);
	// !DECL 0x0041bc20 END
	// !DECL 0x0041c610 BEGIN
	/* 41C610 */ void CBulanek_ResolveAndBindAnimTrack(CDeath* param_1, void* param_2);
	// !DECL 0x0041c610 END
	// !DECL 0x0041c860 BEGIN
	/* 41C860 */ void CBulanek_BindDeathTombstoneAnim(CDeath2* param_1);
	// !DECL 0x0041c860 END
	// !DECL 0x0041d090 BEGIN
	/* 41D090 */ uint CBulanek_CreateRespawnTeleportPair(int* param_1, int param_2, int param_3, char param_4);
	// !DECL 0x0041d090 END
	// !DECL 0x0041db00 BEGIN
	/* 41DB00 */ uint CBulanek_OnTakeDamage(int param_1, int param_2, char param_3);
	// !DECL 0x0041db00 END
	// !DECL 0x0041ea90 BEGIN
	/* 41EA90 */ uchar CBulanek_ApplyPickupEffect(uchar param_1);
	// !DECL 0x0041ea90 END
	// !DECL 0x0041eba0 BEGIN
	/* 41EBA0 */ void ApplyPickup(uchar kind, uchar itemSlot);
	// !DECL 0x0041eba0 END
	// !DECL 0x0041eca0 BEGIN
	/* 41ECA0 */ uchar CBulanek_CycleWeaponPickup(void* param_1);
	// !DECL 0x0041eca0 END
	// !DECL 0x0041ed10 BEGIN
	/* 41ED10 */ uchar CBulanek_OnEvent_tD9_SyncWeaponFromSpawner(void* param_1);
	// !DECL 0x0041ed10 END
	// !DECL 0x0041f770 BEGIN
	/* 41F770 */ void Respawn(bool remote, uchar direction, const int* position);
	// !DECL 0x0041f770 END
	// !DECL 0x0041f900 BEGIN
	/* 41F900 */ uchar CBulanek_OnDeath(uchar param_1, uchar param_2);
	// !DECL 0x0041f900 END
	// !DECL 0x0041fb90 BEGIN
	/* 41FB90 */ void CBulanek_Update(int* param_1);
	// !DECL 0x0041fb90 END
	// !DECL 0x004208c0 BEGIN
	/* 4208C0 */ void TriggerPrimaryActionAndBroadcast();
	// !DECL 0x004208c0 END
	// !DECL 0x00420910 BEGIN
	/* 420910 */ uchar CBulanek_ApplyAction(int param_1, char param_2);
	// !DECL 0x00420910 END
	// !DECL 0x00420a90 BEGIN
	/* 420A90 */ uchar CBulanek_TryBotRandomAction(void* param_1);
	// !DECL 0x00420a90 END
	// !DECL 0x00420b30 BEGIN
	/* 420B30 */ void CBulanek_WeaponSchedulerCallback(uint param_1);
	// !DECL 0x00420b30 END
	// !DECL 0x00420d40 BEGIN
	/* 420D40 */ void CBulanek_OnEvent(ushort param_1, uint* param_2, uint* param_3);
	// !DECL 0x00420d40 END
	// !DECL 0x00422470 BEGIN
	/* 422470 */ static void CBulanek_ReleaseAudioPlayerRef(int* param_1);
	// !DECL 0x00422470 END

	// !DECL 0x0041e4b0 BEGIN
	/* 41E4B0 */ uchar CBulanekCtor(CGame* param_1, uchar param_2, void* param_3, int param_4, void* param_5, int param_6, int param_7, int param_8);
	// !DECL 0x0041e4b0 END

	int facingAxis;
	CDSVideoPlayer player;
	CDSImage::Raster* image;
	CGame* game;
	CWeapon* weapon;
	CDeath* death;
	CDeath2* tombstone;
	CDSImage::Point origin;
	CDSImage::Point collisionOffset;
	CDSImage::Point weaponOffset;
	uchar ammo[6];
	uchar reloadProgress;
	uchar unknown_123;
	uchar quipIndex;
	uchar unknown_125[0x23];
	int previousFacing;
	uchar unknown_14c[8];
	CDSImage::Point previousWeaponOrigin;
	CDSImage::Point movement;
	CDSImage::Raster* previousWeaponImage;
	bool updatingWeapon;
	uchar unknown_169[0x30];
	bool unlimitedAmmo;
	uchar unknown_19a[2];

private:
	// InsertVampires (420550) and InsertOpponent (41F5D0) allocate four slots each.
	bool IsVampireSlot() const { return slot >= 0x20 && slot < 0x24; }
	bool IsScriptOpponentSlot() const { return slot >= 0x24 && slot < 0x28; }
};
// 41F526 allocates the player before calling 41E4B0.
STATIC_ASSERT(sizeof(CBulanek) == 0x19c);
#endif
