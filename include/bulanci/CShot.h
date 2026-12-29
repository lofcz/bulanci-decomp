#ifndef _C_SHOT
#define _C_SHOT

#include "CGameView.h"
#include "CDSImage.h"
#include "CDSUpdatedItem.h"

class CShot : public CGameView, public IDSUpdated {
	CDSImage::Raster* sprite;
	uchar facing;
	uchar shooter;
	uchar shotType;
	uchar activePellets;
	bool expired;
	int spread;
public:
	// !DECL 0x00417030 BEGIN
	/* 417030 */ CShot();
	// !DECL 0x00417030 END
	virtual uchar* GetInterfaceTypeInfo();
	virtual CDSObject* GetOwner();
	virtual void ReleaseObject();
	virtual void OnTimer(uint index);
	// !DECL 0x004170e0 BEGIN
	/* 4170E0 */ uchar* CShot_GetClassTable();
	// !DECL 0x004170e0 END
	// !DECL 0x004170f0 BEGIN
	/* 4170F0 */ // Implicit virtual destructor.
	// !DECL 0x004170f0 END
	// !DECL 0x00417150 BEGIN
	/* 417150 */ uchar CShot_DtorScalar_thunk_Sub18(uchar param_1);
	// !DECL 0x00417150 END
	// !DECL 0x00417160 BEGIN
	/* 417160 */ uchar CShot_DtorScalar_thunk_Sub4(uchar param_1);
	// !DECL 0x00417160 END
	// !DECL 0x00417170 BEGIN
	/* 417170 */ uchar CShot_DtorScalar_thunk_Sub88(uchar param_1);
	// !DECL 0x00417170 END
	// !DECL 0x00417180 BEGIN
	/* 417180 */ uchar CShot_DtorScalar_thunk_Sub10(uchar param_1);
	// !DECL 0x00417180 END
	// !DECL 0x00417190 BEGIN
	/* 417190 */ void* CShot_DtorScalar(uint flags);
	// !DECL 0x00417190 END
	// !DECL 0x00417b30 BEGIN
	/* 417B30 */ void CShot_ComputePelletRect(RECT* base, RECT* pellet, int index);
	// !DECL 0x00417b30 END
	// !DECL 0x00417bd0 BEGIN
	/* 417BD0 */ void CShot_Draw();
	// !DECL 0x00417bd0 END
	// !DECL 0x00418f70 BEGIN
	/* 418F70 */ static CShot* CreateObject();
	// !DECL 0x00418f70 END
	// !DECL 0x00418ed0 BEGIN
	/* 418ED0 */ uchar CShot_ReleaseViaVtable_thunk_Sub88(int param_1);
	// !DECL 0x00418ed0 END
	// !DECL 0x00419b40 BEGIN
	/* 419B40 */ uchar CShot_OnTrackTick_AdvanceFacingRect(void* param_1);
	// !DECL 0x00419b40 END
	// !DECL 0x0041a980 BEGIN
	/* 41A980 */ uchar CDSChain_AdjustThisOffset_ThisMinus84(int param_1);
	// !DECL 0x0041a980 END
	// !DECL 0x0041b1d0 BEGIN
	/* 41B1D0 */ void CShot_SchedulerTick(void* queue);
	// !DECL 0x0041b1d0 END
	// !DECL 0x0041de60 BEGIN
	/* 41DE60 */ uint TraceCollision(int* param_1, int* param_2, uchar* param_3);
	// !DECL 0x0041de60 END
	// !DECL 0x0041df60 BEGIN
	/* 41DF60 */ uchar CShot_Update(int* param_1);
	// !DECL 0x0041df60 END
	// !DECL 0x0041edf0 BEGIN
	/* 41EDF0 */ uchar CShot_Ctor(int* param_1, CGameView* param_2, uchar param_3, uchar param_4, uchar param_5, int param_6);
	// !DECL 0x0041edf0 END

	// !DECL 0x0041dd70 BEGIN
	/* 41DD70 */ uchar CShot_ResolveHit(int param_1, void* param_2);
	// !DECL 0x0041dd70 END
};

STATIC_ASSERT(sizeof(CShot) == 0xb0);

#endif
