#ifndef _C_D_S_AUDIO_PLAYER
#define _C_D_S_AUDIO_PLAYER

#include "CDSWav.h"
#include "CDynPtrArray.h"
#include "CDSDirectSound.h"

class IDSEventHandler;

class CDSAudioSourceRef {
public:
    IDSAudioSource* source;
    ~CDSAudioSourceRef() {
        IDSAudioSource* current = source;
        if (current)
            current->Release();
    }
};

class CDSAudioPlayer : public CDSObject::VirtualBase, public IDSReferenced, public CDSDSPtr {
    friend class CDSDirectSound;
    friend class CDSAudioVideoPlayer;
public:
	// !DECL 0x0043a4f0 BEGIN
	/* 43A4F0 */ CDSAudioPlayer();
	// !DECL 0x0043a4f0 END

    void ReleaseObject();
    uchar* GetInterfaceTypeInfo();
    CDSObject* GetOwner();
    void Release();
    void ClearReceiver() { receiver = 0; }

	// !DECL 0x0043a570 BEGIN
	/* 43A570 */ virtual char** GetObjectClassTable();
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
	/* 43A4A0 */ uchar CDSAudioPlayer_Stop(uchar param_1);
	// !DECL 0x0043a4a0 END
	// !DECL 0x0043a760 BEGIN
	/* 43A760 */ void CDSAudioPlayer_Init(IDSAudioSource* source, uint flags, IDSEventHandler* receiver, uint channel);
	// !DECL 0x0043a760 END
	// !DECL 0x0043a9d0 BEGIN
	/* 43A9D0 */ uchar CDSAudioPlayer_Play(uchar param_1);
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
    uchar refillPending;
    uchar filling;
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
