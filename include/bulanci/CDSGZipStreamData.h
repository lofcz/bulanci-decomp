#ifndef _C_D_S_G_ZIP_STREAM_DATA
#define _C_D_S_G_ZIP_STREAM_DATA

#include "IDSInterface.h"

class CDSGZipStreamData : public CDSObject::VirtualBase, public IDSReferenced {
	friend class CDSGZipStream;
	longlong size;
	uint blockCount;
	longlong* offsets;
public:
	CDSGZipStreamData() : offsets(0) {}
	virtual void ReleaseObject();
	virtual CDSObject* GetOwner();
	// !DECL 0x00435470 BEGIN
	/* 435470 */ static void* CreateObject();
	// !DECL 0x00435470 END
	// !DECL 0x00434fa0 BEGIN
	/* 434FA0 */ virtual char** GetObjectClassTable();
	// !DECL 0x00434fa0 END
	// !DECL 0x00434fc0 BEGIN
	/* 434FC0 */ virtual ~CDSGZipStreamData();
	// !DECL 0x00434fc0 END
};
STATIC_ASSERT(sizeof(CDSGZipStreamData) == 0x20);

#endif
