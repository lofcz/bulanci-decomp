#ifndef _C_D_S_STRM_RES_INFO
#define _C_D_S_STRM_RES_INFO

#include "CDSResInfo.h"

class CDSStrmResInfo : public CDSResInfo {
public:
    longlong streamOffset;
    uint storedSize;

    explicit CDSStrmResInfo(uint key) : CDSResInfo(key) {}
    virtual char** GetObjectClassTable();
    virtual CDSObject* GetOwner();
    virtual void ReleaseObject();

	// !DECL 0x00433940 BEGIN
	/* 433940 */ virtual void Deserialize(IDSStream* stream);
	// !DECL 0x00433940 END
	// !DECL 0x00433980 BEGIN
	/* 433980 */ virtual void Serialize(IDSStream* stream);
	// !DECL 0x00433980 END
	// !DECL 0x00433a90 BEGIN
	/* 433A90 */ uchar* CDSStrmResInfo_GetTypeInfo();
	// !DECL 0x00433a90 END
};

#endif
