#pragma once

#include "IDSAudioSource.h"
#include "IDSStream.h"
#include "CDSClassRegistry.h"
#include "CDynPtrArray.h"
#include "CDSDirectSound.h"
#include "CDSCriticalSection.h"

class CDSVideoPlayer;
class IDSEventHandler;

class CDSAudioPlayer : public CDSObject, public IDSReferenced, public CDSDSPtr {
    static CDSInterfaceLink referencedLink;

    friend class CDSDirectSound;
    friend class CDSAudioVideoPlayer;
public:
    enum { ClassId = 0x28 };
    static ClassRegEntry classInfo;

    enum Channel { EffectsChannel = 1, MusicChannel = 2 };
    enum { ChannelCount = 4 };

    CDSAudioPlayer();
    ~CDSAudioPlayer();

    virtual void ReleaseObject() { ReleaseRef(); }
    virtual CDSObject* GetOwner() { return this; }
    virtual ClassRegEntry* GetObjectClassTable();

    static void* __cdecl CreateObject();
    static CDSAudioPlayer* Create(uint channel, IDSAudioSource* source, int pan,
                                  IDSEventHandler* receiver, bool preload);

    void Init(IDSAudioSource* source, uint bufferCaps, IDSEventHandler* listener, uint channelId);
    void Play(bool loop);
    void Stop(bool notify);
    void ResumePlayback();
    bool IsActive() const { return active != 0; }
    void ClearReceiver() { receiver = 0; }

    int GetVolumePercent() const { return volumePercent; }
    void SetVolumePercent(int percent);
    void SetPan(long pan);

    static void PlayAndRelease(CDSAudioPlayer* player, bool loop = false);
    static void SetChannelBalance(int balance);
    static void StopAll();
    static int ActiveCount() { return activePlayers.size; }
    static CDSAudioPlayer* ActivePlayer(int index) { return activePlayers.Get<CDSAudioPlayer>(index); }

private:
    void StartBuffer();
    void RegisterPlayback();
    void UnregisterPlayback() {
        int index = activePlayers.IndexOf(this);
        if (index >= 0)
            activePlayers.RemoveRange(index, 1);
    }
    void PostCompletion();
    bool OnPlaybackTick();
    bool UpdatePlaybackPosition();
    void FillDirectSoundBuffer();
    void ApplyEffectiveVolume(bool force);
    static void ApplyChannelVolumes(const int* levels, int count);

    enum { BufferDurationMs = 4000, ChunksPerBuffer = 8, FullVolume = 100 };
    enum {
        SupportedBufferCaps = DSBCAPS_STATIC | DSBCAPS_CTRLPAN |
                              DSBCAPS_CTRLVOLUME | DSBCAPS_GETCURRENTPOSITION2
    };

    static int channelAttenuation[ChannelCount];
    static bool channelAttenuationInitialized;
    static CDynPtrArray activePlayers;
    static CDSCriticalSection refillLock;
    static CDynPtrArray streamingPlayers;

    CDSReference<IDSAudioSource> input;
    CDSVideoPlayer* video;
    IDirectSoundBuffer* soundBuffer;
    IDSEventHandler* receiver;
    bool streaming;
    bool looping;
    bool sourceOpen;
    bool notifyOnCompletion;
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
