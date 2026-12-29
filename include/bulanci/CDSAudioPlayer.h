#ifndef _C_D_S_AUDIO_PLAYER
#define _C_D_S_AUDIO_PLAYER

#include "CDSWav.h"
#include "CDSClassRegistry.h"
#include "CDynPtrArray.h"
#include "CDSDirectSound.h"

class IDSEventHandler;

extern "C" {
    __declspec(dllimport) void __stdcall EnterCriticalSection(CRITICAL_SECTION* section);
    __declspec(dllimport) void __stdcall LeaveCriticalSection(CRITICAL_SECTION* section);
}
class AudioPlayerLock {
    CRITICAL_SECTION* section;
public:
    AudioPlayerLock(CRITICAL_SECTION* lock) : section(lock) { EnterCriticalSection(lock); }
    ~AudioPlayerLock() { LeaveCriticalSection(section); }
};

class CDSAudioSourceRef {
public:
    IDSAudioSource* source;
    CDSAudioSourceRef() : source(0) {}
    explicit CDSAudioSourceRef(CDSObject* resource) : source(0) {
        extern CDSClassRegistry audioSourceInterface;
        if (resource)
            source = static_cast<IDSAudioSource*>(resource->CheckedCast(audioSourceInterface.id));
    }
    ~CDSAudioSourceRef() {
        IDSAudioSource* current = source;
        if (current)
            current->Release();
    }
};

class CDSAudioPlayer : public CDSObject, public IDSReferenced, public CDSDSPtr {
    friend class CGaming;
    friend class CDSDirectSound;
    friend class CDSAudioVideoPlayer;
public:
	// !DECL 0x0043a630 BEGIN
	/* 43A630 */ static void* __cdecl CreateObject();
	// !DECL 0x0043a630 END
	// !DECL 0x0043aa70 BEGIN
	/* 43AA70 */ void ResumePlayback();
	// !DECL 0x0043aa70 END
	// !DECL 0x004223c0 BEGIN
	/* 4223C0 */ static void PlayAndRelease(CDSAudioPlayer* player, bool loop);
	// !DECL 0x004223c0 END
	// !DECL 0x004223e0 BEGIN
	/* 4223E0 */ static void SetPanPreview(int balance);
	// !DECL 0x004223e0 END
	// !DECL 0x0043a0d0 BEGIN
	/* 43A0D0 */ void SetVolumePercent(int percent);
	// !DECL 0x0043a0d0 END
	// !DECL 0x0043a030 BEGIN
	/* 43A030 */ void SetPan(long pan);
	// !DECL 0x0043a030 END
	// !DECL 0x0043a5e0 BEGIN
	/* 43A5E0 */ static void ApplyPanTable(const int* levels, int count);
	// !DECL 0x0043a5e0 END
	// !DECL 0x0043a590 BEGIN
	/* 43A590 */ static void StopAll();
	// !DECL 0x0043a590 END
	// !DECL 0x0043a4f0 BEGIN
	/* 43A4F0 */ CDSAudioPlayer();
	// !DECL 0x0043a4f0 END

	// !DECL 0x00422310 BEGIN
	/* 422310 */ static CDSAudioPlayer* Create(uint channel, IDSAudioSource* source, int pan, IDSEventHandler* receiver, bool preload);
	// !DECL 0x00422310 END
    void ReleaseObject();
    CDSClassRegistry* GetInterfaceTypeInfo();
    CDSObject* GetOwner();
    void Release();
    bool IsActive() const { return active != 0; }
    int GetVolumePercent() const { return volume; }
    void ClearReceiver() { receiver = 0; }

	// !DECL 0x0043a570 BEGIN
	/* 43A570 */ virtual ClassRegEntry* GetObjectClassTable();
	// !DECL 0x0043a570 END
	// !DECL 0x0043a580 BEGIN
	// Generated from the virtual destructor.
	// !DECL 0x0043a580 END

	// !DECL 0x0043a650 BEGIN
	/* 43A650 */ ~CDSAudioPlayer();
	// !DECL 0x0043a650 END
	// !DECL 0x0043a740 BEGIN
	// Generated from the virtual destructor.
	// !DECL 0x0043a740 END

	// !DECL 0x0043a060 BEGIN
	/* 43A060 */ void ApplyEffectiveVolume(bool force);
	// !DECL 0x0043a060 END
	// !DECL 0x0043a0f0 BEGIN
	/* 43A0F0 */ bool UpdatePlaybackPosition();
	// !DECL 0x0043a0f0 END
	// !DECL 0x0043a1f0 BEGIN
	/* 43A1F0 */ bool CDSAudioPlayer_OnPlaybackTick();
	// !DECL 0x0043a1f0 END
	// !DECL 0x0043a350 BEGIN
	/* 43A350 */ void FillDirectSoundBuffer();
	// !DECL 0x0043a350 END
	// !DECL 0x0043a4a0 BEGIN
	/* 43A4A0 */ void CDSAudioPlayer_Stop(uchar notify);
	// !DECL 0x0043a4a0 END
	// !DECL 0x0043a760 BEGIN
	/* 43A760 */ void CDSAudioPlayer_Init(IDSAudioSource* source, uint options, IDSEventHandler* target, uint channelId);
	// !DECL 0x0043a760 END
	// !DECL 0x0043a9d0 BEGIN
	/* 43A9D0 */ void CDSAudioPlayer_Play(uchar loop);
	// !DECL 0x0043a9d0 END
private:
    CDSAudioSourceRef input;
    CDSVideoPlayer* video;
    IDirectSoundBuffer* soundBuffer;
    IDSEventHandler* receiver;
    uchar streaming;
    uchar looping;
    uchar sourceOpen;
    uchar notifyOnCompletion;
    uchar registered;
    uchar playing;
    uchar active;
    // The timer requests a refill, and the sound worker clears it after writing.
    volatile uchar refillPending;
    // The worker sets this while holding the buffer so the timer can skip the tick.
    volatile uchar filling;
    uint bytesRead;
    void* sourceHandle;
    uint bufferBytes;
    uint chunkBytes;
    uint writeCursor;
    uint playCursor;
    uint playBase;
    uint startTime;
    uint stopTime;
    uint channel;
    int appliedVolume;
    int volume;
};

#endif
