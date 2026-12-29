#include "CDSAudioPlayer.h"
#include "CDSApp.h"
#include "CDSVideoPlayer.h"
#include "GameEvent.h"
#include <string.h>

int channelAttenuation[CDSAudioPlayer::ChannelCount];
bool channelAttenuationInitialized;

// !FUNC 0x0047d7d0 BEGIN
CDynPtrArray activePlayers;
// !FUNC 0x0047d7d0 END

// !FUNC 0x0047ec70 BEGIN
// !FUNC 0x0047ec70 END

// !FUNC 0x0047d7e0 BEGIN
CDSCriticalSection audioPlayerLock;
// !FUNC 0x0047d7e0 END

// !FUNC 0x0047ec30 BEGIN
// !FUNC 0x0047ec30 END

// !FUNC 0x0047d800 BEGIN
CDynPtrArray activeAudioPlayers;
// !FUNC 0x0047d800 END

// !FUNC 0x0047ec90 BEGIN
// !FUNC 0x0047ec90 END

// !FUNC 0x0047d810 BEGIN
ClassRegEntry audioPlayerClass(CDSAudioPlayer::ClassId, &objectClass, CDSAudioPlayer::CreateObject);
// !FUNC 0x0047d810 END

// !FUNC 0x0047ec40 BEGIN
// !FUNC 0x0047ec40 END

// !FUNC 0x0047d840 BEGIN
CDSInterfaceLink audioPlayerReferenced(&audioPlayerClass, &referencedInterface,
    CastClassInterface<CDSAudioPlayer, IDSReferenced>);
// !FUNC 0x0047d840 END

// !FUNC 0x0047ec50 BEGIN
// !FUNC 0x0047ec50 END

// !FUNC 0x0043a630 BEGIN
void* __cdecl CDSAudioPlayer::CreateObject() {
    return new CDSAudioPlayer;
}
// !FUNC 0x0043a630 END

// !FUNC 0x0043aa70 BEGIN
void CDSAudioPlayer::ResumePlayback() {
    CDSAudioPlayer_Stop(true);
    ApplyEffectiveVolume(false);
    active = true;
    startTimeMs += elapsedMilliseconds - stopTimeMs;
    playing = true;
    if (soundBuffer)
        CDSDirectSound::CheckResult(soundBuffer->Play(0, 0, (streaming | looping) ? DSBPLAY_LOOPING : 0));
    activePlayers.Insert(this, 0, true);
    AddRef();
    notifyOnCompletion = true;
}
// !FUNC 0x0043aa70 END

// !FUNC 0x004223c0 BEGIN
void CDSAudioPlayer::PlayAndRelease(CDSAudioPlayer* player, bool loop) {
    player->CDSAudioPlayer_Play(loop);
    player->ReleaseObject();
}
// !FUNC 0x004223c0 END

// !FUNC 0x004223e0 BEGIN
void CDSAudioPlayer::SetPanPreview(int balance) {
    const int attenuationStep = 50;
    int levels[2];
    levels[EffectsChannel - 1] = balance < 0 ? balance * attenuationStep : DSBVOLUME_MAX;
    levels[MusicChannel - 1] = balance > 0 ? balance * -attenuationStep : DSBVOLUME_MAX;
    ApplyPanTable(levels, sizeof(levels) / sizeof(*levels));
}
// !FUNC 0x004223e0 END

// !FUNC 0x0043a0d0 BEGIN
void CDSAudioPlayer::SetVolumePercent(int percent) {
    volumePercent = percent;
    ApplyEffectiveVolume(false);
}
// !FUNC 0x0043a0d0 END

// !FUNC 0x0043a030 BEGIN
void CDSAudioPlayer::SetPan(long pan) {
    if (soundBuffer)
        CDSDirectSound::CheckResult(soundBuffer->SetPan(pan));
}
// !FUNC 0x0043a030 END

// !FUNC 0x0043a5e0 BEGIN
void CDSAudioPlayer::ApplyPanTable(const int* levels, int count) {
    memcpy(channelAttenuation, levels, count * sizeof(*levels));
    channelAttenuationInitialized = true;
    int i = activePlayers.size;
    while (i)
        static_cast<CDSAudioPlayer*>(activePlayers.entries[--i])->ApplyEffectiveVolume(false);
}
// !FUNC 0x0043a5e0 END

// !FUNC 0x0043a590 BEGIN
void CDSAudioPlayer::StopAll() {
    int i = activePlayers.size;
    while (i)
        static_cast<CDSAudioPlayer*>(activePlayers.entries[--i])->CDSAudioPlayer_Stop(true);
    while (activePlayers.size)
        dsApp->PumpTick();
}
// !FUNC 0x0043a590 END

// !FUNC 0x0043a4f0 BEGIN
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
    volumePercent = 100;
}
// !FUNC 0x0043a4f0 END

// !FUNC 0x0043a570 BEGIN
ClassRegEntry* CDSAudioPlayer::GetObjectClassTable() {
    return &audioPlayerClass;
}
// !FUNC 0x0043a570 END

// !FUNC 0x0043a580 BEGIN
// !FUNC 0x0043a580 END

// !FUNC 0x0043a650 BEGIN
CDSAudioPlayer::~CDSAudioPlayer() {
    if (registeredForRefills) {
        CDSLockGuard guard(&audioPlayerLock);
        int index = activeAudioPlayers.IndexOf(this);
        if (index >= 0)
            activeAudioPlayers.RemoveRange(index, 1);
        registeredForRefills = false;
    }
    if (sourceOpen)
        input->Close(sourceHandle);
    if (soundBuffer)
        soundBuffer->Release();
}
// !FUNC 0x0043a650 END

// !FUNC 0x0043a740 BEGIN
// !FUNC 0x0043a740 END

// !FUNC 0x0043a060 BEGIN
void CDSAudioPlayer::ApplyEffectiveVolume(bool force) {
    int attenuation = channel ? channelAttenuation[channel - 1] : DSBVOLUME_MAX;
    int effective = (attenuation - DSBVOLUME_MIN) * volumePercent / 100 + DSBVOLUME_MIN;
    if (effective != appliedVolume || force) {
        if (soundBuffer)
            CDSDirectSound::CheckResult(soundBuffer->SetVolume(effective));
        appliedVolume = effective;
    }
}
// !FUNC 0x0043a060 END

// !FUNC 0x0043a0f0 BEGIN
bool CDSAudioPlayer::UpdatePlaybackPosition() {
    bool ended = false;
    if (soundBuffer) {
        uint sourceLength = input->format.byteLength;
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
        ulonglong elapsedMs = elapsedMilliseconds - startTimeMs;
        bufferStart = static_cast<uint>(elapsedMs * (format.bitsPerSample / 8)
                                        * format.sampleRate * format.channels / 1000);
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
// !FUNC 0x0043a0f0 END

// !FUNC 0x0043a1f0 BEGIN
bool CDSAudioPlayer::CDSAudioPlayer_OnPlaybackTick() {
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
                currentSound->PostEvent(CDSEventRecord::Notify, GameEvent::SoundEnded, reinterpret_cast<uint>(this), 0);
                return false;
            }
            if ((status & DSBSTATUS_BUFFERLOST) || !(status & DSBSTATUS_PLAYING)) {
                complete = true;
            } else if ((status & DSBSTATUS_LOOPING) && !refillPending && streaming) {
                canRefill = true;
            }
        } else {
            if (playing && !looping && elapsedMilliseconds - startTimeMs > input->DurationMs())
                playing = false;
            if (!playing) {
                complete = true;
            } else if (!refillPending && streaming) {
                canRefill = true;
            }
        }
        if (complete) {
            active = false;
            currentSound->PostEvent(CDSEventRecord::Notify, GameEvent::SoundEnded, reinterpret_cast<uint>(this), 0);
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
                video->SeekToFrame(static_cast<int>(static_cast<longlong>(frames) * position / format.byteLength));
            }
        }
    }
    return requestFill;
}
// !FUNC 0x0043a1f0 END

// !FUNC 0x0043a350 BEGIN
void CDSAudioPlayer::FillDirectSoundBuffer() {
    refilling = true;
    try {
        uint sourceLength = input->format.byteLength;
        uint audioBytes = chunkBytes;
        if (!looping && sourceLength - bytesRead < audioBytes)
            audioBytes = sourceLength - bytesRead;
        void* data = 0;
        DWORD lockedBytes = chunkBytes;
        if (soundBuffer)
            CDSDirectSound::CheckResult(soundBuffer->Lock(writeCursor, chunkBytes, &data, &lockedBytes, 0, 0, 0));
        if (audioBytes)
            input->Read(&sourceHandle, data, audioBytes);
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
// !FUNC 0x0043a350 END

// !FUNC 0x0043a4a0 BEGIN
void CDSAudioPlayer::CDSAudioPlayer_Stop(uchar notify) {
    if (active) {
        IDirectSoundBuffer* buffer = soundBuffer;
        notifyOnCompletion = notify;
        if (buffer)
            buffer->Stop();
        playing = false;
        while (active)
            CDSAudioPlayer_OnPlaybackTick();
        stopTimeMs = elapsedMilliseconds;
    }
}
// !FUNC 0x0043a4a0 END

// !FUNC 0x0043a760 BEGIN
void CDSAudioPlayer::CDSAudioPlayer_Init(IDSAudioSource* source, uint options, IDSEventHandler* target, uint channelId) {
    options &= DSBCAPS_STATIC | DSBCAPS_CTRLPAN | DSBCAPS_CTRLVOLUME | DSBCAPS_GETCURRENTPOSITION2;
    if (channelId)
        options |= DSBCAPS_CTRLVOLUME;

    source->AddRef();
    input.Reset(source);
    channel = channelId;
    uint initialBytes = source->format.byteLength;
    uint capacity = source->format.byteLength;
    chunkBytes = source->format.BytesPerSecond() * BufferDurationMs / 1000 / ChunksPerBuffer;
    bufferBytes = chunkBytes * ChunksPerBuffer;
    receiver = target;

    sourceHandle = source->Open();
    sourceOpen = true;
    streaming = (options & DSBCAPS_STATIC) != DSBCAPS_STATIC;
    if (streaming) {
        if (capacity <= bufferBytes) {
            options |= DSBCAPS_STATIC;
            streaming = false;
        } else {
            capacity = bufferBytes;
            initialBytes = bufferBytes;
        }
    }
    if (streaming) {
        CDSLockGuard guard(&audioPlayerLock);
        activeAudioPlayers.Insert(this, 0, true);
        registeredForRefills = true;
    }
    if ((options & DSBCAPS_STATIC) && source->cachedBuffer) {
        if (currentSound->HasAudioDevice())
            soundBuffer = currentSound->DuplicateSoundBuffer(source->cachedBuffer);
    } else {
        DWORD wrappedBytes = 0;
        void* data = 0;
        void* wrappedData = 0;
        DWORD lockedBytes = capacity;
        if (currentSound->HasAudioDevice()) {
            soundBuffer = currentSound->CreateSoundBuffer(source->format.channels, source->format.sampleRate,
                source->format.bitsPerSample, options, capacity);
            CDSDirectSound::CheckResult(soundBuffer->Lock(0, capacity, &data, &lockedBytes,
                                                          &wrappedData, &wrappedBytes, 0));
        }
        source->Read(&sourceHandle, data, initialBytes);
        bytesRead += initialBytes;
        if (currentSound->HasAudioDevice())
            CDSDirectSound::CheckResult(soundBuffer->Unlock(data, initialBytes, wrappedData, wrappedBytes));
    }
    writeCursor = 0;
    playCursor = 0;
    bufferStart = 0;
    if ((options & DSBCAPS_STATIC) && !source->cachedBuffer && currentSound->HasAudioDevice()) {
        source->cachedBuffer = soundBuffer;
        soundBuffer->AddRef();
    }
    if (!streaming) {
        source->Close(sourceHandle);
        sourceOpen = false;
    }
    ApplyEffectiveVolume(true);
}
// !FUNC 0x0043a760 END

// !FUNC 0x0043a9d0 BEGIN
void CDSAudioPlayer::CDSAudioPlayer_Play(uchar loop) {
    CDSAudioPlayer_Stop(true);
    looping = loop;
    if (soundBuffer)
        CDSDirectSound::CheckResult(soundBuffer->SetCurrentPosition(0));
    ApplyEffectiveVolume(false);
    active = true;
    startTimeMs = elapsedMilliseconds;
    playing = true;
    if (soundBuffer)
        CDSDirectSound::CheckResult(soundBuffer->Play(0, 0, (streaming | looping) ? DSBPLAY_LOOPING : 0));
    activePlayers.Insert(this, 0, true);
    AddRef();
    notifyOnCompletion = true;
}
// !FUNC 0x0043a9d0 END

