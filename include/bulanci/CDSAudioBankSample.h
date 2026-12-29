#ifndef _C_D_S_AUDIO_BANK_SAMPLE
#define _C_D_S_AUDIO_BANK_SAMPLE

#include "CDSWav.h"
#include "_Globals.h"

#include "CDSDSPtr.h"
class SampleBuffer {
public:
    uchar* samples;
    SampleBuffer() : samples(0) {}
    void Reset() {
        if (samples)
            reinterpret_cast<_Globals*>(&DAT_004b7c94)->Runtime_Free(samples);
    }
    ~SampleBuffer() { Reset(); }
    void Allocate(uint bytes) {
        Reset();
        samples = 0;
        samples = static_cast<uchar*>(reinterpret_cast<_Globals*>(&DAT_004b7c94)->Runtime_MallocOrThrow(bytes));
    }
};
class CDSAudioBankSample : public CDSObject::VirtualBase, public IDSAudioSource, public IDSReferenced, public CDSDSPtr {
    SampleBuffer buffer;
public:
    void ReleaseObject();
    uchar* GetInterfaceTypeInfo();
    CDSObject* GetOwner();
    void GetSourceInfo();
    void* Open();
    void Read(void** handle, void* buffer, uint size);
    void Close(void* handle);
	// !DECL 0x00429340 BEGIN
	/* 429340 */ virtual char** GetObjectClassTable();
	// !DECL 0x00429340 END
	// !DECL 0x00429350 BEGIN
	/* 429350 */ // Implicit destructor and interface adjustments.
	// !DECL 0x00429350 END
	// !DECL 0x00429360 BEGIN
	/* 429360 */ // Implicit destructor and interface adjustments.
	// !DECL 0x00429360 END
	// !DECL 0x00429370 BEGIN
	/* 429370 */ // Implicit destructor and interface adjustments.
	// !DECL 0x00429370 END
	// !DECL 0x00429510 BEGIN
	/* 429510 */ // Implicit destructor and interface adjustments.
	// !DECL 0x00429510 END

	// !DECL 0x00429530 BEGIN
	/* 429530 */ CDSAudioBankSample(IDSAudioSource* source, void** cursor, uint bytes);
	// !DECL 0x00429530 END
};

#endif
