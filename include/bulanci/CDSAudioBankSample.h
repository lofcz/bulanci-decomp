#ifndef _C_D_S_AUDIO_BANK_SAMPLE
#define _C_D_S_AUDIO_BANK_SAMPLE

#include "CDSWav.h"
#include "CDSAllocator.h"
#include "_Globals.h"

#include "CDSDSPtr.h"
class SampleBuffer {
public:
    uchar* samples;
    SampleBuffer() : samples(0) {}
    void Reset() {
        if (samples)
            DAT_004b7c94.Free(samples);
    }
    ~SampleBuffer() { Reset(); }
    void Allocate(uint bytes) {
        Reset();
        samples = 0;
        samples = static_cast<uchar*>(DAT_004b7c94.Allocate(bytes));
    }
};
class CDSAudioBankSample : public CDSObject, public IDSAudioSource, public IDSReferenced, public CDSDSPtr {
    SampleBuffer buffer;
    CDSAudioBankSample() {}
public:
    void ReleaseObject() { ReleaseRef(); }
    CDSObject* GetOwner() { return this; }
    // Samples already have a format and use the handle as a byte offset.
    void GetSourceInfo() {}
    void* Open() { return 0; }
    // !DECL 0x004291d0 BEGIN
    void Read(void** handle, void* output, uint size);
    // !DECL 0x004291d0 END
    void Close(void*) {}
	// !DECL 0x00429340 BEGIN
	/* 429340 */ virtual ClassRegEntry* GetObjectClassTable();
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
    // !DECL 0x004294d0 BEGIN
    static void* CreateObject();
    // !DECL 0x004294d0 END
	// !DECL 0x00429510 BEGIN
	/* 429510 */ // Implicit destructor and interface adjustments.
	// !DECL 0x00429510 END

	// !DECL 0x00429530 BEGIN
	/* 429530 */ CDSAudioBankSample(IDSAudioSource* source, void** cursor, uint bytes);
	// !DECL 0x00429530 END
};

#endif
