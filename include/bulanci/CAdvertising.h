#ifndef _C_ADVERTISING
#define _C_ADVERTISING

#include "CWindow.h"
#include "CDSUpdatedItem.h"

struct CDSInterfaceLink;

class CAdvertising : public CWindow, public IDSUpdated {
	static ClassRegEntry registration;
	static CDSInterfaceLink updatedLink;

	uint unknown88;
	bool dismissBlocked;
public:
	virtual CDSClassRegistry* GetInterfaceTypeInfo();
	virtual CDSObject* GetOwner();
	virtual void ReleaseObject();
	// !DECL 0x0040aca0 BEGIN
	/* 40ACA0 */ void ArmDismissTimer(uint delayMs);
	// !DECL 0x0040aca0 END
	// !DECL 0x0040acc0 BEGIN
	/* 40ACC0 */ bool CAdvertising_Dismiss();
	// !DECL 0x0040acc0 END
	// !DECL 0x0040b4b0 BEGIN
	/* 40B4B0 */ virtual void OnTimer(uint index);
	// !DECL 0x0040b4b0 END
	// !DECL 0x0040b4d0 BEGIN
	/* 40B4D0 */ virtual void OnMouseDown(const int* point, ushort buttons);
	// !DECL 0x0040b4d0 END
	// !DECL 0x0040b500 BEGIN
	/* 40B500 */ virtual bool CDSView_OnKeyDown(uchar key, bool repeat);
	// !DECL 0x0040b500 END
	// !DECL 0x0040e5f0 BEGIN
	/* 40E5F0 */ CAdvertising();
	// !DECL 0x0040e5f0 END
	// !DECL 0x0040e710 BEGIN
	/* 40E710 */ virtual ClassRegEntry* GetObjectClassTable();
	// !DECL 0x0040e710 END
	// !DECL 0x0040e720 BEGIN
	// !DECL 0x0040e720 END
	// !DECL 0x0040e730 BEGIN
	// !DECL 0x0040e730 END
	// !DECL 0x0040e740 BEGIN
	// !DECL 0x0040e740 END
	// !DECL 0x0040e750 BEGIN
	// !DECL 0x0040e750 END
	// !DECL 0x0040fb70 BEGIN
	// !DECL 0x0040fb70 END
	// !DECL 0x0040fe30 BEGIN
	/* 40FE30 */ void LoadSplashImage(uint key, uint delayMs);
	// !DECL 0x0040fe30 END

	// !DECL 0x00401a10 BEGIN
	// !DECL 0x00401a10 END
	// !DECL 0x0040f250 BEGIN
	static void* __cdecl CreateObject();
	// !DECL 0x0040f250 END
};
STATIC_ASSERT(sizeof(CAdvertising) == 0x90);

#endif
