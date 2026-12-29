#include "CDSAudioPlayer.h"
#include "CDSApp.h"
#include "CDSVideoPlayer.h"
#include "_Globals.h"
#include "CDSDirectXException.h"
#include <string.h>

int channelAttenuation[4];
bool channelAttenuationInitialized;

// !FUNC 0x0047d7d0 BEGIN
/* 47D7D0-47D7DC 0000C */
CDynPtrArray activePlayers;
// !FUNC 0x0047d7d0 END

// !FUNC 0x0047ec70 BEGIN
/* 47EC70-47EC87 00017 */
// Generated exit callback for activePlayers.
// !FUNC 0x0047ec70 END

// !FUNC 0x0047d7e0 BEGIN
/* 47D7E0-47D7F7 00017 */
CDSCriticalSection audioPlayerLock;
// !FUNC 0x0047d7e0 END

// !FUNC 0x0047ec30 BEGIN
/* 47EC30-47EC3C 0000C */
// Generated exit callback for audioPlayerLock.
// !FUNC 0x0047ec30 END

// !FUNC 0x0047d800 BEGIN
/* 47D800-47D80C 0000C */
CDynPtrArray activeAudioPlayers;
// !FUNC 0x0047d800 END

// !FUNC 0x0047ec90 BEGIN
/* 47EC90-47ECA7 00017 */
// Generated exit callback for activeAudioPlayers.
// !FUNC 0x0047ec90 END

// !FUNC 0x0047d810 BEGIN
ClassRegEntry audioPlayerClass(40, &DAT_004b7bfc, CDSAudioPlayer::CreateObject);
// !FUNC 0x0047d810 END

// !FUNC 0x0047ec40 BEGIN
// Compiler-generated exit callback for audioPlayerClass.
// !FUNC 0x0047ec40 END

// !FUNC 0x0047d840 BEGIN
CDSInterfaceLink audioPlayerReferenced(&audioPlayerClass, &DAT_004b7c20,
    CastClassInterface<CDSAudioPlayer, IDSReferenced>);
// !FUNC 0x0047d840 END

// !FUNC 0x0047ec50 BEGIN
// Compiler-generated exit callback for audioPlayerReferenced.
// !FUNC 0x0047ec50 END

// !FUNC 0x0043a630 BEGIN
/* 43A630-43A648 00018 */
void* __cdecl CDSAudioPlayer::CreateObject() {
    return new CDSAudioPlayer;
}
// !FUNC 0x0043a630 END

// !FUNC 0x0043aa70 BEGIN
/* 43AA70-43AADE 0006E */
void CDSAudioPlayer::ResumePlayback() {
    CDSAudioPlayer_Stop(1);
    ApplyEffectiveVolume(false);
    active = 1;
    startTime += DAT_004b3bd8 - stopTime;
    playing = 1;
    if (soundBuffer) {
        HRESULT result = soundBuffer->Play(0, 0, (streaming | looping) ? 1 : 0);
        if (result < 0)
            CDSDirectXException::CDSDirectXException_ThrowFromHresult(1, result);
    }
    activePlayers.Insert(this, 0, true);
    ++refCount;
    notifyOnCompletion = 1;
}
// !FUNC 0x0043aa70 END

// !FUNC 0x004223c0 BEGIN
/* 4223C0-4223DB 0001B */
void CDSAudioPlayer::PlayAndRelease(CDSAudioPlayer* player, bool loop) {
    player->CDSAudioPlayer_Play(loop);
    player->ReleaseObject();
}
// !FUNC 0x004223c0 END

// !FUNC 0x004223e0 BEGIN
/* 4223E0-422427 00047 */
void CDSAudioPlayer::SetPanPreview(int balance) {
    int levels[2];
    levels[0] = balance < 0 ? balance * 50 : 0;
    levels[1] = balance > 0 ? balance * -50 : 0;
    ApplyPanTable(levels, 2);
}
// !FUNC 0x004223e0 END

// !FUNC 0x0043a0d0 BEGIN
/* 43A0D0-43A0E4 00014 */
void CDSAudioPlayer::SetVolumePercent(int percent) {
    volume = percent;
    ApplyEffectiveVolume(false);
}
// !FUNC 0x0043a0d0 END

// !FUNC 0x0043a030 BEGIN
/* 43A030-43A058 00028 */
void CDSAudioPlayer::SetPan(long pan) {
    if (soundBuffer) {
        HRESULT result = soundBuffer->SetPan(pan);
        if (result < 0)
            CDSDirectXException::CDSDirectXException_ThrowFromHresult(1, result);
    }
}
// !FUNC 0x0043a030 END

// !FUNC 0x0043a5e0 BEGIN
/* 43A5E0-43A629 00049 */
void CDSAudioPlayer::ApplyPanTable(const int* levels, int count) {
    memcpy(channelAttenuation, levels, count * sizeof(*levels));
    channelAttenuationInitialized = true;
    int i = activePlayers.size;
    while (i)
        static_cast<CDSAudioPlayer*>(activePlayers.entries[--i])->ApplyEffectiveVolume(false);
}
// !FUNC 0x0043a5e0 END

// !FUNC 0x0043a590 BEGIN
/* 43A590-43A5D6 00046 */
void CDSAudioPlayer::StopAll() {
    int i = activePlayers.size;
    while (i)
        static_cast<CDSAudioPlayer*>(activePlayers.entries[--i])->CDSAudioPlayer_Stop(1);
    while (activePlayers.size)
        static_cast<CDSApp*>(DAT_004b3b88)->PumpTick();
}
// !FUNC 0x0043a590 END

// !FUNC 0x0043a4f0 BEGIN
/* 43A4F0-43A567 00077 */
CDSAudioPlayer::CDSAudioPlayer() {
    video = 0;
    soundBuffer = 0;
    receiver = 0;
    bytesRead = 0;
    sourceOpen = 0;
    active = 0;
    notifyOnCompletion = 1;
    refillPending = 0;
    filling = 0;
    registered = 0;
    playing = 0;
    channel = 0;
    appliedVolume = 0;
    startTime = 0;
    stopTime = 0;
    if (!channelAttenuationInitialized) {
        channelAttenuation[0] = 0;
        channelAttenuation[1] = 0;
        channelAttenuation[2] = 0;
        channelAttenuation[3] = 0;
        channelAttenuationInitialized = true;
    }
    volume = 100;
}
// !FUNC 0x0043a4f0 END

// !FUNC 0x0043a570 BEGIN
/* 43A570-43A576 00006 */
ClassRegEntry* CDSAudioPlayer::GetObjectClassTable() {
    return &audioPlayerClass;
}
// !FUNC 0x0043a570 END

// !FUNC 0x0043a580 BEGIN
// Generated from the virtual destructor.
// !FUNC 0x0043a580 END

// !FUNC 0x0043a650 BEGIN
/* 43A650-43A73A 000EA */
CDSAudioPlayer::~CDSAudioPlayer() {
    if (registered) {
        CDSLockGuard guard(&audioPlayerLock);
        int index = activeAudioPlayers.IndexOf(this);
        if (index >= 0)
            activeAudioPlayers.RemoveRange(index, 1);
        registered = 0;
    }
    if (sourceOpen)
        input.source->Close(sourceHandle);
    if (soundBuffer)
        soundBuffer->Release();
}
// !FUNC 0x0043a650 END

// !FUNC 0x0043a740 BEGIN
// Generated from the virtual destructor.
// !FUNC 0x0043a740 END

// !FUNC 0x0043a060 BEGIN
/* 43A060-43A0C9 00069 */
void CDSAudioPlayer::ApplyEffectiveVolume(bool force) {
    int attenuation = channel ? channelAttenuation[channel - 1] : 0;
    int effective = (attenuation + 10000) * volume / 100 - 10000;
    if (effective != appliedVolume || force) {
        if (soundBuffer) {
            HRESULT result = soundBuffer->SetVolume(effective);
            if (result < 0)
                CDSDirectXException::CDSDirectXException_ThrowFromHresult(1, result);
        }
        appliedVolume = effective;
    }
}
// !FUNC 0x0043a060 END

// !FUNC 0x0043a0f0 BEGIN
/* 43A0F0-43A1E7 000F7 */
bool CDSAudioPlayer::UpdatePlaybackPosition() {
    bool ended = false;
    if (soundBuffer) {
        uint length = input.source->format.length;
        DWORD play, write;
        HRESULT result = soundBuffer->GetCurrentPosition(&play, &write);
        if (result < 0)
            CDSDirectXException::CDSDirectXException_ThrowFromHresult(1, result);
        if (play < playCursor)
            playBase += bufferBytes;
        if (playBase + play >= length) {
            if (!looping) {
                soundBuffer->Stop();
                playing = 0;
                ended = true;
            }
            playBase -= length;
        }
        playCursor = play;
    } else {
        const IDSAudioSource::Format& format = input.source->format;
        playBase = static_cast<uint>(static_cast<ulonglong>(DAT_004b3bd8 - startTime)
            * (format.bitsPerSample / 8) * format.rate * format.channels / 1000);
        if (playBase > format.length) {
            if (!looping) {
                playing = 0;
                ended = true;
            }
            playBase -= format.length;
        }
        playCursor = playBase % bufferBytes;
        playBase -= playCursor;
    }
    return ended;
}
// !FUNC 0x0043a0f0 END

// !FUNC 0x0043a1f0 BEGIN
/* 43A1F0-43A34B 0015B */
bool CDSAudioPlayer::CDSAudioPlayer_OnPlaybackTick() {
    enum { Playing = 1, BufferLost = 2, Looping = 4 };
    bool requestFill = false;
    if (active) {
        if (filling)
            return false;

        bool positionUpdated = false;
        bool ended;
        bool complete = false;
        if (soundBuffer) {
            DWORD status;
            if (soundBuffer->GetStatus(&status) < 0) {
                active = false;
                currentSound->PostEvent(0x200, 1, reinterpret_cast<uint>(this), 0);
                return false;
            }
            if ((status & BufferLost) || !(status & Playing)) {
                complete = true;
            } else if ((status & Looping) && !refillPending && streaming) {
                ended = UpdatePlaybackPosition();
                positionUpdated = true;
                if (!ended) {
                    uint boundary = playCursor / chunkBytes * chunkBytes;
                    if (boundary < writeCursor)
                        boundary += bufferBytes;
                    if (boundary > writeCursor + chunkBytes) {
                        refillPending = true;
                        requestFill = true;
                    }
                }
            }
        } else {
            if (playing && !looping && DAT_004b3bd8 - startTime > input.source->DurationMs())
                playing = false;
            if (!playing) {
                complete = true;
            } else if (!refillPending && streaming) {
                ended = UpdatePlaybackPosition();
                positionUpdated = true;
                if (!ended) {
                    uint boundary = playCursor / chunkBytes * chunkBytes;
                    if (boundary < writeCursor)
                        boundary += bufferBytes;
                    if (boundary > writeCursor + chunkBytes) {
                        refillPending = true;
                        requestFill = true;
                    }
                }
            }
        }
        if (complete) {
            active = false;
            currentSound->PostEvent(0x200, 1, reinterpret_cast<uint>(this), 0);
            return false;
        }
        if (video) {
            if (!positionUpdated)
                ended = UpdatePlaybackPosition();
            if (!ended) {
                int frames = video->FrameCount();
                const IDSAudioSource::Format& format = input.source->format;
                uint position = playBase + playCursor;
                if (position > format.length)
                    position = format.length;
                video->SeekToFrame(static_cast<int>(static_cast<longlong>(frames) * position / format.length));
            }
        }
    }
    return requestFill;
}
// !FUNC 0x0043a1f0 END

// !FUNC 0x0043a350 BEGIN
/* 43A350-43A494 00144 */
void CDSAudioPlayer::FillDirectSoundBuffer() {
    filling = 1;
    try {
        uint length = input.source->format.length;
        uint count = chunkBytes;
        if (!looping && length - bytesRead < count)
            count = length - bytesRead;
        void* data = 0;
        DWORD lockedBytes = chunkBytes;
        if (soundBuffer) {
            HRESULT result = soundBuffer->Lock(writeCursor, chunkBytes, &data, &lockedBytes, 0, 0, 0);
            if (result < 0)
                CDSDirectXException::CDSDirectXException_ThrowFromHresult(1, result);
        }
        if (count)
            input.source->Read(&sourceHandle, data, count);
        bytesRead += count;
        if (bytesRead >= length && looping)
            bytesRead -= length;
        if (count < chunkBytes && soundBuffer)
            memset(static_cast<uchar*>(data) + count, 0, chunkBytes - count);
        if (soundBuffer) {
            HRESULT result = soundBuffer->Unlock(data, lockedBytes, 0, 0);
            if (result < 0)
                CDSDirectXException::CDSDirectXException_ThrowFromHresult(1, result);
        }
        writeCursor += chunkBytes;
        if (writeCursor == bufferBytes)
            writeCursor = 0;
        refillPending = 0;
    } catch (CDSException*) {
        filling = 0;
        throw;
    }
    filling = 0;
}
// !FUNC 0x0043a350 END

// !FUNC 0x0043a4a0 BEGIN
/* 43A4A0-43A4EA 0004A */
void CDSAudioPlayer::CDSAudioPlayer_Stop(uchar notify) {
    if (active) {
        IDirectSoundBuffer* buffer = soundBuffer;
        notifyOnCompletion = notify;
        if (buffer)
            buffer->Stop();
        playing = 0;
        while (active) {
            CDSAudioPlayer_OnPlaybackTick();
        }
        stopTime = DAT_004b3bd8;
    }
}
// !FUNC 0x0043a4a0 END

// !FUNC 0x0043a760 BEGIN
/* 43A760-43A9D0 00270 */
void CDSAudioPlayer::CDSAudioPlayer_Init(IDSAudioSource* source, uint options, IDSEventHandler* target, uint channelId) {
    options &= 0x100c2;
    if (channelId)
        options |= 0x80;

    source->AddRef();
    if (input.source)
        input.source->Release();
    input.source = source;
    channel = channelId;
    uint readBytes = source->format.length;
    uint size = source->format.length;
    chunkBytes = (source->format.bitsPerSample / 8 * source->format.channels * source->format.rate * 4000 / 1000) / 8;
    bufferBytes = chunkBytes * 8;
    receiver = target;

    sourceHandle = source->Open();
    sourceOpen = true;
    streaming = (options & 2) != 2;
    if (streaming) {
        if (size <= bufferBytes) {
            options |= 2;
            streaming = false;
        } else {
            size = bufferBytes;
            readBytes = bufferBytes;
        }
    }
    if (streaming) {
        CDSLockGuard guard(&audioPlayerLock);
        activeAudioPlayers.Insert(this, 0, true);
        registered = true;
    }
    if ((options & 2) && source->deviceBuffer) {
        if (currentSound->HasAudioDevice())
            soundBuffer = currentSound->DuplicateSoundBuffer(source->deviceBuffer);
    } else {
        DWORD secondSize = 0;
        void* first = 0;
        void* second = 0;
        DWORD firstSize = size;
        if (currentSound->HasAudioDevice()) {
            soundBuffer = currentSound->CreateSoundBuffer(source->format.channels, source->format.rate,
                source->format.bitsPerSample, options, size);
            HRESULT hr = soundBuffer->Lock(0, size, &first, &firstSize, &second, &secondSize, 0);
            if (hr < 0)
                CDSDirectXException::CDSDirectXException_ThrowFromHresult(1, hr);
        }
        source->Read(&sourceHandle, first, readBytes);
        bytesRead += readBytes;
        if (currentSound->HasAudioDevice()) {
            HRESULT hr = soundBuffer->Unlock(first, readBytes, second, secondSize);
            if (hr < 0)
                CDSDirectXException::CDSDirectXException_ThrowFromHresult(1, hr);
        }
    }
    writeCursor = 0;
    playCursor = 0;
    playBase = 0;
    if ((options & 2) && !source->deviceBuffer && currentSound->HasAudioDevice()) {
        source->deviceBuffer = soundBuffer;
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
/* 43A9D0-43AA63 00093 */
void CDSAudioPlayer::CDSAudioPlayer_Play(uchar loop) {
    CDSAudioPlayer_Stop(1);
    looping = loop;
    if (soundBuffer) {
        HRESULT result = soundBuffer->SetCurrentPosition(0);
        if (result < 0)
            CDSDirectXException::CDSDirectXException_ThrowFromHresult(1, result);
    }
    ApplyEffectiveVolume(false);
    active = 1;
    startTime = DAT_004b3bd8;
    playing = 1;
    if (soundBuffer) {
        HRESULT result = soundBuffer->Play(0, 0, (streaming | looping) ? 1 : 0);
        if (result < 0)
            CDSDirectXException::CDSDirectXException_ThrowFromHresult(1, result);
    }
    activePlayers.Insert(this, 0, true);
    ++refCount;
    notifyOnCompletion = 1;
}
// !FUNC 0x0043a9d0 END

