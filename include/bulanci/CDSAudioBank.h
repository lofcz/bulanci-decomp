#ifndef _C_D_S_AUDIO_BANK
#define _C_D_S_AUDIO_BANK

#include "CDSPtrSlotVec.h"
#include "CDSDirectSound.h"

#include "CDSResInfo.h"

class CDSAudioBank : public CDSObject, public IDSReferenced, public IDSResource,
                     public IDSStreamable, public CDSDSPtr {
    // !DECL 0x00429280 BEGIN
    struct SampleReader;
    // !DECL 0x00429280 END
    CDSPtrSlotVec samples;
public:
    void ReleaseObject();
    CDSClassRegistry* GetInterfaceTypeInfo();
    CDSObject* GetOwner();
    void Release();
    void Serialize(IDSStream*);

	// !DECL 0x00422430 BEGIN
	/* 422430 */ static CDSAudioPlayer* TriggerBankSample(uint channel, CDSAudioBank* bank, int index, int pan, IDSEventHandler* receiver, bool preload);
	// !DECL 0x00422430 END
	// !DECL 0x00429240 BEGIN
	/* 429240 */ void ReleaseSampleSlots();
	// !DECL 0x00429240 END
	// !DECL 0x004292f0 BEGIN
	/* 4292F0 */ virtual ClassRegEntry* GetObjectClassTable();
	// !DECL 0x004292f0 END
	// !DECL 0x00429310 BEGIN
	// Generated from the virtual destructor.
	// !DECL 0x00429310 END
	// !DECL 0x00429320 BEGIN
	// Generated from the virtual destructor.
	// !DECL 0x00429320 END
	// !DECL 0x00429330 BEGIN
	// Generated from the virtual destructor.
	// !DECL 0x00429330 END
	// !DECL 0x004293e0 BEGIN
	/* 4293E0 */ ~CDSAudioBank();
	// !DECL 0x004293e0 END
	// !DECL 0x00429600 BEGIN
	/* 429600 */ void Deserialize(IDSStream* stream);
	// !DECL 0x00429600 END

	// !DECL 0x00429470 BEGIN
	/* 429470 */ static void* __cdecl Create();
	// !DECL 0x00429470 END
	// !DECL 0x004294b0 BEGIN
	// Generated from the virtual destructor.
	// !DECL 0x004294b0 END
};

extern ClassRegEntry audioBankClass;

#endif
