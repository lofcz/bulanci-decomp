#pragma once

#include "IDSAudioSource.h"
#include "IDSStream.h"
#include "CDSClassRegistry.h"
#include "CDynPtrArray.h"
#include "CDSDirectSound.h"
#include "CDSCriticalSection.h"

class IDSEventHandler;

class CDSAudioPlayer : public CDSObject, public IDSReferenced, public CDSDSPtr {
    friend class CDSDirectSound;
    friend class CDSAudioVideoPlayer;
public:
    enum { ClassId = 0x28 };

    enum Channel { EffectsChannel = 1, MusicChannel = 2 };
    enum { ChannelCount = 4 };

    static void* __cdecl CreateObject();
    void ResumePlayback();
    static void PlayAndRelease(CDSAudioPlayer* player, bool loop);
    static void SetChannelBalance(int balance);
    void SetVolumePercent(int percent);
    void SetPan(long pan);
    static void ApplyChannelVolumes(const int* levels, int count);
    static void StopAll();
    static int ActiveCount() { return activePlayers.size; }
    static CDSAudioPlayer* ActivePlayer(int index) { return activePlayers.Get<CDSAudioPlayer>(index); }
    CDSAudioPlayer();

    static CDSAudioPlayer* Create(uint channel, IDSAudioSource* source, int pan,
                                  IDSEventHandler* receiver, bool preload);
    virtual void ReleaseObject() { ReleaseRef(); }
    virtual CDSObject* GetOwner() { return this; }
    bool IsActive() const { return active != 0; }
    int GetVolumePercent() const { return volumePercent; }
    void ClearReceiver() { receiver = 0; }

    virtual ClassRegEntry* GetObjectClassTable();

    ~CDSAudioPlayer();

    void ApplyEffectiveVolume(bool force);
    bool UpdatePlaybackPosition();
    bool OnPlaybackTick();
    void FillDirectSoundBuffer();
    void Stop(uchar notify);
    void Init(IDSAudioSource* source, uint options, IDSEventHandler* target, uint channelId);
    void Play(uchar loop);
private:
    enum { BufferDurationMs = 4000, ChunksPerBuffer = 8 };

    static int channelAttenuation[ChannelCount];
    static bool channelAttenuationInitialized;
    static CDynPtrArray activePlayers;
    static CDSCriticalSection refillLock;
    static CDynPtrArray streamingPlayers;

    CDSReference<IDSAudioSource> input;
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
    IDSAudioSource::Handle sourceHandle;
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
