#ifndef _C_RUCH
#define _C_RUCH

#include "CDSView.h"
#include "CDSUpdatedItem.h"

class CRuch : public CDSView, public IDSUpdated {
public:
	virtual uchar* GetInterfaceTypeInfo();
	virtual CDSObject* GetOwner();
	virtual void ReleaseObject();
	// !DECL 0x00423c20 BEGIN
	/* 423C20 */ CRuch();
	// !DECL 0x00423c20 END
	// !DECL 0x00423d00 BEGIN
	/* 423D00 */ uchar* CRuch_GetClassTable();
	// !DECL 0x00423d00 END
	// !DECL 0x00423d10 BEGIN
	// !DECL 0x00423d10 END
	// !DECL 0x00423d70 BEGIN
	// !DECL 0x00423d70 END
	// !DECL 0x00423d80 BEGIN
	// !DECL 0x00423d80 END
	// !DECL 0x00423d90 BEGIN
	// !DECL 0x00423d90 END
	// !DECL 0x00423da0 BEGIN
	// !DECL 0x00423da0 END
	// !DECL 0x00423dc0 BEGIN
	// !DECL 0x00423dc0 END
	// !DECL 0x00423de0 BEGIN
	virtual void OnTimer(uint index);
	// !DECL 0x00423de0 END
	// !DECL 0x00423e60 BEGIN
	/* 423E60 */ void CRuch_Render_DrawVerticalLine(uchar param_1);
	// !DECL 0x00423e60 END
	// !DECL 0x00424430 BEGIN
	/* 424430 */ static CRuch* CreateObject();
	// !DECL 0x00424430 END
};

STATIC_ASSERT(sizeof(CRuch) == 0x80);

#endif
