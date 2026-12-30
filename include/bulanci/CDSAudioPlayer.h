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
    DS_DECLARE_CLASS(CDSAudioPlayer);

    enum { ChannelCount = 4 };

    CDSAudioPlayer();
    ~CDSAudioPlayer();

    virtual void ReleaseObject() { ReleaseRef(); }
    virtual CDSObject* GetOwner() { return this; }

    void Init(IDSAudioSource* source, uint bufferCaps, IDSEventHandler* listener, uint channelId);
    void Play(bool loop);
    void Stop(bool notify);
    void ResumePlayback();
    bool IsActive() const { return active != 0; }
    void ClearReceiver() { receiver = 0; }

    int GetVolumePercent() const { return volumePercent; }
    void SetVolumePercent(int percent);
    void SetPan(long pan);

    static void ApplyChannelVolumes(const int* levels, int count);
    static void StopAll();
    static int RegisteredCount() { return activePlayers.size; }
    static CDSAudioPlayer* RegisteredPlayer(int index) { return activePlayers.Get<CDSAudioPlayer>(index); }

private:
    void StartBuffer();
    void RegisterPlayback();
    void RemoveFrom(CDynPtrArray& players) {
        int index = players.IndexOf(this);
        if (index >= 0)
            players.RemoveRange(index, 1);
    }
    void UnregisterPlayback() { RemoveFrom(activePlayers); }
    void PostCompletion();
    IDSEventHandler* CompletionReceiver() const { return notifyReceiver ? receiver : 0; }
    bool OnPlaybackTick();
    bool UpdatePlaybackPosition();
    void FillDirectSoundBuffer();
    static void RefillPendingStreams() {
        for (int i = streamingPlayers.size; i;) {
            CDSAudioPlayer* player = streamingPlayers.Get<CDSAudioPlayer>(--i);
            if (player->refillPending)
                player->FillDirectSoundBuffer();
        }
    }
    void ApplyEffectiveVolume(bool force);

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
    bool notifyReceiver;
    bool registeredForRefills;
    bool fallbackPlaying;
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

C_ASSERT(sizeof(CDSAudioPlayer) == 0x58);
