#ifndef BULANCI_CDS_AUDIO_PLAYER_H
#define BULANCI_CDS_AUDIO_PLAYER_H

#include "IDSAudioSource.h"
#include "IDSStream.h"
#include "CDSClassRegistry.h"
#include "CDynPtrArray.h"
#include "CDSDirectSound.h"
#include "CDSCriticalSection.h"

class IDSEventHandler;

extern CDynPtrArray activePlayers;
extern CDSCriticalSection audioPlayerLock;
extern CDynPtrArray activeAudioPlayers;

class CDSAudioPlayer : public CDSObject, public IDSReferenced, public CDSDSPtr {
    friend class CDSDirectSound;
    friend class CDSAudioVideoPlayer;

public:
    enum { ClassId = 0x28 };

    enum Channel { EffectsChannel = 1, MusicChannel = 2 };
    enum { ChannelCount = 4 };

    // !DECL 0x0043a630 BEGIN
    static void* __cdecl CreateObject();
    // !DECL 0x0043a630 END
    // !DECL 0x0043aa70 BEGIN
    void ResumePlayback();
    // !DECL 0x0043aa70 END
    // !DECL 0x004223c0 BEGIN
    static void PlayAndRelease(CDSAudioPlayer* player, bool loop);
    // !DECL 0x004223c0 END
    // !DECL 0x004223e0 BEGIN
    static void SetPanPreview(int balance);
    // !DECL 0x004223e0 END
    // !DECL 0x0043a0d0 BEGIN
    void SetVolumePercent(int percent);
    // !DECL 0x0043a0d0 END
    // !DECL 0x0043a030 BEGIN
    void SetPan(long pan);
    // !DECL 0x0043a030 END
    // !DECL 0x0043a5e0 BEGIN
    static void ApplyPanTable(const int* levels, int count);
    // !DECL 0x0043a5e0 END
    // !DECL 0x0043a590 BEGIN
    static void StopAll();
    // !DECL 0x0043a590 END
    // !DECL 0x0043a4f0 BEGIN
    CDSAudioPlayer();
    // !DECL 0x0043a4f0 END

    // !DECL 0x00422310 BEGIN
    static CDSAudioPlayer* Create(uint channel, IDSAudioSource* source, int pan,
                                  IDSEventHandler* receiver, bool preload);
    // !DECL 0x00422310 END
    virtual void ReleaseObject() { ReleaseRef(); }
    virtual CDSObject* GetOwner() { return this; }
    bool IsActive() const { return active != 0; }
    int GetVolumePercent() const { return volumePercent; }
    void ClearReceiver() { receiver = 0; }

    // !DECL 0x0043a570 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x0043a570 END
    // !DECL 0x0043a580 BEGIN
    // !DECL 0x0043a580 END

    // !DECL 0x0043a650 BEGIN
    ~CDSAudioPlayer();
    // !DECL 0x0043a650 END
    // !DECL 0x0043a740 BEGIN
    // !DECL 0x0043a740 END

    // !DECL 0x0043a060 BEGIN
    void ApplyEffectiveVolume(bool force);
    // !DECL 0x0043a060 END
    // !DECL 0x0043a0f0 BEGIN
    bool UpdatePlaybackPosition();
    // !DECL 0x0043a0f0 END
    // !DECL 0x0043a1f0 BEGIN
    bool CDSAudioPlayer_OnPlaybackTick();
    // !DECL 0x0043a1f0 END
    // !DECL 0x0043a350 BEGIN
    void FillDirectSoundBuffer();
    // !DECL 0x0043a350 END
    // !DECL 0x0043a4a0 BEGIN
    void CDSAudioPlayer_Stop(uchar notify);
    // !DECL 0x0043a4a0 END
    // !DECL 0x0043a760 BEGIN
    void CDSAudioPlayer_Init(IDSAudioSource* source, uint options, IDSEventHandler* target, uint channelId);
    // !DECL 0x0043a760 END
    // !DECL 0x0043a9d0 BEGIN
    void CDSAudioPlayer_Play(uchar loop);
    // !DECL 0x0043a9d0 END

private:
    enum { BufferDurationMs = 4000, ChunksPerBuffer = 8 };

    CDSStreamReference<IDSAudioSource> input;
    CDSVideoPlayer* video;
    IDirectSoundBuffer* soundBuffer;
    IDSEventHandler* receiver;
    uchar streaming;
    uchar looping;
    bool sourceOpen;
    uchar notifyOnCompletion;
    bool registeredForRefills;
    bool playing;
    volatile uchar active;
    volatile uchar refillPending;
    volatile uchar refilling;
    uint bytesRead;
    void* sourceHandle;
    uint bufferBytes;
    uint chunkBytes;
    uint writeCursor;
    uint playCursor;
    uint bufferStart;
    uint startTimeMs;
    uint stopTimeMs;
    uint channel;
    int appliedVolume;
    int volumePercent;
};

STATIC_ASSERT(sizeof(CDSAudioPlayer) == 0x58);

#endif
