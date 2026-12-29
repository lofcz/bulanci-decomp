#include "CDSAudioPlayer.h"
#include "CDSApp.h"
#include "CDSVideoPlayer.h"
#include "IDSEventHandler.h"
#include <string.h>

int CDSAudioPlayer::channelAttenuation[ChannelCount];
bool CDSAudioPlayer::channelAttenuationInitialized;
CDynPtrArray CDSAudioPlayer::activePlayers;
CDSCriticalSection CDSAudioPlayer::refillLock;
CDynPtrArray CDSAudioPlayer::streamingPlayers;

ClassRegEntry CDSAudioPlayer::classInfo(ClassId, &CDSObject::classInfo, CreateObject);

CDSInterfaceLink CDSAudioPlayer::referencedLink(&classInfo, &IDSReferenced::interfaceInfo,
    CastClassInterface<CDSAudioPlayer, IDSReferenced>);

void* __cdecl CDSAudioPlayer::CreateObject() {
    return new CDSAudioPlayer;
}

inline void CDSAudioPlayer::StartBuffer() {
    playing = true;
    if (soundBuffer)
        CDSDirectSound::CheckResult(soundBuffer->Play(0, 0, (streaming | looping) ? DSBPLAY_LOOPING : 0));
}

inline void CDSAudioPlayer::RegisterPlayback() {
    activePlayers.Insert(this, 0, true);
    AddRef();
    notifyOnCompletion = true;
}

void CDSAudioPlayer::ResumePlayback() {
    Stop(true);
    ApplyEffectiveVolume(false);
    active = true;
    startTimeMs += CDSApp::GetElapsedTime() - stopTimeMs;
    StartBuffer();
    RegisterPlayback();
}

void CDSAudioPlayer::PlayAndRelease(CDSAudioPlayer* player, bool loop) {
    player->Play(loop);
    player->ReleaseObject();
}

void CDSAudioPlayer::SetChannelBalance(int balance) {
    const int attenuationStep = 50;
    int levels[2];
    levels[EffectsChannel - 1] = balance < 0 ? balance * attenuationStep : DSBVOLUME_MAX;
    levels[MusicChannel - 1] = balance > 0 ? balance * -attenuationStep : DSBVOLUME_MAX;
    ApplyChannelVolumes(levels, _countof(levels));
}

void CDSAudioPlayer::SetVolumePercent(int percent) {
    volumePercent = percent;
    ApplyEffectiveVolume(false);
}

void CDSAudioPlayer::SetPan(long pan) {
    if (soundBuffer)
        CDSDirectSound::CheckResult(soundBuffer->SetPan(pan));
}

void CDSAudioPlayer::ApplyChannelVolumes(const int* levels, int count) {
    memcpy(channelAttenuation, levels, count * sizeof(*levels));
    channelAttenuationInitialized = true;
    for (int i = activePlayers.size; i;)
        ActivePlayer(--i)->ApplyEffectiveVolume(false);
}

void CDSAudioPlayer::StopAll() {
    for (int i = activePlayers.size; i;)
        ActivePlayer(--i)->Stop(true);
    while (activePlayers.size)
        dsApp->PumpTick();
}

CDSAudioPlayer::CDSAudioPlayer() {
    video = 0;
    soundBuffer = 0;
    receiver = 0;
    bytesRead = 0;
    sourceOpen = false;
    active = false;
    notifyOnCompletion = true;
    refillPending = false;
    refilling = false;
    registeredForRefills = false;
    playing = false;
    channel = 0;
    appliedVolume = DSBVOLUME_MAX;
    startTimeMs = 0;
    stopTimeMs = 0;
    if (!channelAttenuationInitialized) {
        for (int i = 0; i < ChannelCount; ++i)
            channelAttenuation[i] = DSBVOLUME_MAX;
        channelAttenuationInitialized = true;
    }
    volumePercent = FullVolume;
}

ClassRegEntry* CDSAudioPlayer::GetObjectClassTable() {
    return &classInfo;
}

CDSAudioPlayer::~CDSAudioPlayer() {
    if (registeredForRefills) {
        CDSLockGuard guard(&refillLock);
        int index = streamingPlayers.IndexOf(this);
        if (index >= 0)
            streamingPlayers.RemoveRange(index, 1);
        registeredForRefills = false;
    }
    if (sourceOpen)
        input->Close(sourceHandle);
    if (soundBuffer)
        soundBuffer->Release();
}

void CDSAudioPlayer::ApplyEffectiveVolume(bool force) {
    int attenuation = channel ? channelAttenuation[channel - 1] : DSBVOLUME_MAX;
    int effective = (attenuation - DSBVOLUME_MIN) * volumePercent / FullVolume + DSBVOLUME_MIN;
    if (effective != appliedVolume || force) {
        if (soundBuffer)
            CDSDirectSound::CheckResult(soundBuffer->SetVolume(effective));
        appliedVolume = effective;
    }
}

bool CDSAudioPlayer::UpdatePlaybackPosition() {
    bool ended = false;
    if (soundBuffer) {
        const uint sourceLength = input->format.byteLength;
        DWORD playPosition, writePosition;
        CDSDirectSound::CheckResult(soundBuffer->GetCurrentPosition(&playPosition, &writePosition));
        if (playPosition < playCursor)
            bufferStart += bufferBytes;
        if (bufferStart + playPosition >= sourceLength) {
            if (!looping) {
                soundBuffer->Stop();
                playing = false;
                ended = true;
            }
            bufferStart -= sourceLength;
        }
        playCursor = playPosition;
    } else {
        const IDSAudioSource::Format& format = input->format;
        ULONGLONG elapsedMs = CDSApp::GetElapsedTime() - startTimeMs;
        bufferStart = static_cast<uint>(
            elapsedMs * format.BytesPerSample() * format.sampleRate * format.channels /
            IDSAudioSource::Format::MillisecondsPerSecond);
        if (bufferStart > format.byteLength) {
            if (!looping) {
                playing = false;
                ended = true;
            }
            bufferStart -= format.byteLength;
        }
        playCursor = bufferStart % bufferBytes;
        bufferStart -= playCursor;
    }
    return ended;
}

inline void CDSAudioPlayer::PostCompletion() {
    directSound->PostEvent(
        CDSEventRecord::Notify, CDSEventRecord::SoundEnded, CDSEventRecord::SenderData(this), 0);
}

bool CDSAudioPlayer::OnPlaybackTick() {
    bool requestFill = false;
    if (active) {
        if (refilling)
            return false;

        bool positionUpdated = false;
        bool ended;
        bool complete = false;
        bool canRefill = false;
        if (soundBuffer) {
            DWORD status;
            if (FAILED(soundBuffer->GetStatus(&status))) {
                active = false;
                PostCompletion();
                return false;
            }
            if ((status & DSBSTATUS_BUFFERLOST) || !(status & DSBSTATUS_PLAYING)) {
                complete = true;
            } else if ((status & DSBSTATUS_LOOPING) && !refillPending && streaming) {
                canRefill = true;
            }
        } else {
            if (playing && !looping) {
                const uint durationMs = input->DurationMs();
                if (CDSApp::GetElapsedTime() - startTimeMs > durationMs)
                    playing = false;
            }
            if (!playing) {
                complete = true;
            } else if (!refillPending && streaming) {
                canRefill = true;
            }
        }
        if (complete) {
            active = false;
            PostCompletion();
            return false;
        }

        if (canRefill) {
            ended = UpdatePlaybackPosition();
            positionUpdated = true;
            if (!ended) {
                uint playingChunkStart = playCursor / chunkBytes * chunkBytes;
                if (playingChunkStart < writeCursor)
                    playingChunkStart += bufferBytes;
                if (playingChunkStart > writeCursor + chunkBytes) {
                    refillPending = true;
                    requestFill = true;
                }
            }
        }
        if (video) {
            if (!positionUpdated)
                ended = UpdatePlaybackPosition();
            if (!ended) {
                int frames = video->FrameCount();
                const IDSAudioSource::Format& format = input->format;
                uint position = bufferStart + playCursor;
                if (position > format.byteLength)
                    position = format.byteLength;
                video->SeekToFrame(
                    static_cast<int>(static_cast<LONGLONG>(frames) * position / format.byteLength));
            }
        }
    }
    return requestFill;
}

void CDSAudioPlayer::FillDirectSoundBuffer() {
    refilling = true;
    try {
        const uint sourceLength = input->format.byteLength;
        uint audioBytes = chunkBytes;
        if (!looping) {
            const uint remainingBytes = sourceLength - bytesRead;
            if (remainingBytes < audioBytes)
                audioBytes = remainingBytes;
        }
        void* data = 0;
        DWORD lockedBytes = chunkBytes;
        if (soundBuffer)
            CDSDirectSound::CheckResult(
                soundBuffer->Lock(writeCursor, chunkBytes, &data, &lockedBytes, 0, 0, 0));
        if (audioBytes)
            input->Read(sourceHandle, data, audioBytes);
        bytesRead += audioBytes;
        if (bytesRead >= sourceLength && looping)
            bytesRead -= sourceLength;
        if (audioBytes < chunkBytes && soundBuffer)
            memset(static_cast<uchar*>(data) + audioBytes, 0, chunkBytes - audioBytes);
        if (soundBuffer)
            CDSDirectSound::CheckResult(soundBuffer->Unlock(data, lockedBytes, 0, 0));
        writeCursor += chunkBytes;
        if (writeCursor == bufferBytes)
            writeCursor = 0;
        refillPending = false;
    } catch (CDSException*) {
        refilling = false;
        throw;
    }
    refilling = false;
}

void CDSAudioPlayer::Stop(bool notify) {
    if (active) {
        IDirectSoundBuffer* buffer = soundBuffer;
        notifyOnCompletion = notify;
        if (buffer)
            buffer->Stop();
        playing = false;
        while (active)
            OnPlaybackTick();
        stopTimeMs = CDSApp::GetElapsedTime();
    }
}

void CDSAudioPlayer::Init(IDSAudioSource* source, uint bufferCaps, IDSEventHandler* listener,
                          uint channelId) {
    bufferCaps &= SupportedBufferCaps;
    if (channelId)
        bufferCaps |= DSBCAPS_CTRLVOLUME;

    source->AddRef();
    input.Reset(source);
    channel = channelId;
    const IDSAudioSource::Format& format = source->format;
    uint initialReadBytes = format.byteLength;
    uint capacityBytes = format.byteLength;
    chunkBytes = format.BufferBytes(BufferDurationMs) / ChunksPerBuffer;
    bufferBytes = chunkBytes * ChunksPerBuffer;
    receiver = listener;

    sourceHandle = source->Open();
    sourceOpen = true;
    streaming = (bufferCaps & DSBCAPS_STATIC) != DSBCAPS_STATIC;
    if (streaming) {
        if (capacityBytes <= bufferBytes) {
            bufferCaps |= DSBCAPS_STATIC;
            streaming = false;
        } else {
            capacityBytes = bufferBytes;
            initialReadBytes = bufferBytes;
        }
    }
    if (streaming) {
        CDSLockGuard guard(&refillLock);
        streamingPlayers.Insert(this, 0, true);
        registeredForRefills = true;
    }
    if ((bufferCaps & DSBCAPS_STATIC) && source->cachedBuffer) {
        if (directSound->HasAudioDevice())
            soundBuffer = directSound->DuplicateSoundBuffer(source->cachedBuffer);
    } else {
        DWORD wrappedBytes = 0;
        void* data = 0;
        void* wrappedData = 0;
        DWORD lockedBytes = capacityBytes;
        if (directSound->HasAudioDevice()) {
            soundBuffer = directSound->CreateSoundBuffer(
                format.channels, format.sampleRate, format.bitsPerSample, bufferCaps, capacityBytes);
            CDSDirectSound::CheckResult(
                soundBuffer->Lock(0, capacityBytes, &data, &lockedBytes, &wrappedData, &wrappedBytes, 0));
        }
        source->Read(sourceHandle, data, initialReadBytes);
        bytesRead += initialReadBytes;
        if (directSound->HasAudioDevice())
            CDSDirectSound::CheckResult(
                soundBuffer->Unlock(data, initialReadBytes, wrappedData, wrappedBytes));
    }
    writeCursor = 0;
    playCursor = 0;
    bufferStart = 0;
    if ((bufferCaps & DSBCAPS_STATIC) && !source->cachedBuffer && directSound->HasAudioDevice()) {
        source->cachedBuffer = soundBuffer;
        soundBuffer->AddRef();
    }
    if (!streaming) {
        source->Close(sourceHandle);
        sourceOpen = false;
    }
    ApplyEffectiveVolume(true);
}

void CDSAudioPlayer::Play(bool loop) {
    Stop(true);
    looping = loop;
    if (soundBuffer)
        CDSDirectSound::CheckResult(soundBuffer->SetCurrentPosition(0));
    ApplyEffectiveVolume(false);
    active = true;
    startTimeMs = CDSApp::GetElapsedTime();
    StartBuffer();
    RegisterPlayback();
}
