#include "CDSDirectSound.h"
#include "CDSClassRegistry.h"
#include "CDSCriticalSection.h"
#include "CDynPtrArray.h"
#include "CDSAudioPlayer.h"
#include "CDSApiException.h"
#include "CDSApp.h"
#include "GameEvent.h"
#include <limits.h>

CDSDirectSound* CDSDSPtr::directSound;

ClassRegEntry CDSDirectSound::classInfo(ClassId, &CDSObject::classInfo, CreateObject);

CDSInterfaceLink CDSDirectSound::updatedLink(&classInfo, &IDSUpdated::interfaceInfo,
    CastClassInterface<CDSDirectSound, IDSUpdated>);

CDSInterfaceLink CDSDirectSound::eventHandlerLink(&classInfo, &IDSEventHandler::interfaceInfo,
    CastClassInterface<CDSDirectSound, IDSEventHandler>);

CDSInterfaceLink CDSDirectSound::runnableLink(&classInfo, &IDSRunnable::interfaceInfo,
    CastClassInterface<CDSDirectSound, IDSRunnable>);

CDSObject* CDSDirectSound::GetOwner() {
    return this;
}

ClassRegEntry* CDSDirectSound::GetObjectClassTable() {
    return &classInfo;
}

void CDSDirectSound::OnTimer(uint) {
    int refillRequests = 0;
    for (int i = CDSAudioPlayer::ActiveCount(); i; ) {
        CDSAudioPlayer* player = CDSAudioPlayer::ActivePlayer(--i);
        if (player->OnPlaybackTick())
            ++refillRequests;
    }
    if (refillRequests)
        SetEvent(wakeEvent);
}

void CDSDirectSound::Run() {
    for (;;) {
        if (WaitForSingleObject(wakeEvent, INFINITE) == WAIT_FAILED)
            CDSApiException::ThrowLastError();
        if (stopping)
            return;

        CDSLockGuard guard(&CDSAudioPlayer::refillLock);
        for (int i = CDSAudioPlayer::streamingPlayers.size; i; ) {
            CDSAudioPlayer* player = CDSAudioPlayer::streamingPlayers.Get<CDSAudioPlayer>(--i);
            if (player->refillPending)
                player->FillDirectSoundBuffer();
        }
    }
}

void CDSDirectSound::HandleEvent(CDSEventRecord* event) {
    if (event->category != CDSEventRecord::Notify || event->message != GameEvent::SoundEnded)
        return;
    CDSAudioPlayer* player = CDSEventRecord::Sender<CDSAudioPlayer>(event->first);
    if (player->notifyOnCompletion) {
        IDSEventHandler* listener = player->receiver;
        if (listener && listener != this)
            listener->SendEvent(CDSEventRecord::Notify, GameEvent::SoundEnded, event->first, 0);
    }
    player->UnregisterPlayback();
    player->ReleaseObject();
    ConsumeEvent(event);
}

void CDSDirectSound::InitWaveFormat(WAVEFORMATEX& format, ushort channels, uint sampleRate, ushort bitsPerSample) {
    format.wFormatTag = WAVE_FORMAT_PCM;
    format.nChannels = channels;
    format.nSamplesPerSec = sampleRate;
    format.wBitsPerSample = bitsPerSample;
    format.nBlockAlign = static_cast<WORD>(channels * bitsPerSample / CHAR_BIT);
    format.nAvgBytesPerSec = sampleRate * format.nBlockAlign;
    format.cbSize = 0;
}

void CDSDirectSound::InitPrimary(HWND window, ushort channels, uint sampleRate, ushort bitsPerSample) {
    primaryFormat.sampleRate = sampleRate;
    primaryFormat.bitsPerSample = bitsPerSample;
    primaryFormat.channels = channels;
    primaryFormat.byteLength = 0;
    if (FAILED(CoCreateInstance(CLSID_DirectSound, NULL, CLSCTX_ALL, IID_IDirectSound,
                                reinterpret_cast<void**>(&device))) ||
        FAILED(device->Initialize(NULL))) {
        if (device)
            device->Release();
        device = NULL;
        return;
    }
    if (SUCCEEDED(device->SetCooperativeLevel(window, DSSCL_EXCLUSIVE))) {
        WAVEFORMATEX format;
        InitWaveFormat(format, channels, sampleRate, bitsPerSample);
        primaryBuffer = CreateSoundBuffer(channels, sampleRate, bitsPerSample, DSBCAPS_PRIMARYBUFFER, 0);
        if (SUCCEEDED(primaryBuffer->SetFormat(&format)) &&
            SUCCEEDED(primaryBuffer->Play(0, 0, DSBPLAY_LOOPING)))
            return;
        primaryBuffer->Release();
        primaryBuffer = NULL;
    }
    device->Release();
    device = NULL;
}

void CDSDirectSound::StopAllAndReleaseCom() {
    CDSAudioPlayer::StopAll();
    if (device) {
        if (primaryBuffer) {
            primaryBuffer->Release();
            primaryBuffer = NULL;
        }
        device->Release();
        device = NULL;
    }
}

IDirectSoundBuffer* CDSDirectSound::CreateSoundBuffer(ushort channels, uint sampleRate, ushort bitsPerSample,
                                                       uint bufferCaps, uint bufferBytes) {
    WAVEFORMATEX format;
    WAVEFORMATEX* pcm = NULL;
    if (!(bufferCaps & DSBCAPS_PRIMARYBUFFER)) {
        InitWaveFormat(format, channels, sampleRate, bitsPerSample);
        pcm = &format;
    }
    DSBUFFERDESC description = {};
    description.dwSize = sizeof(description);
    description.dwFlags = bufferCaps;
    description.dwBufferBytes = bufferBytes;
    description.lpwfxFormat = pcm;
    IDirectSoundBuffer* buffer;
    CheckResult(device->CreateSoundBuffer(&description, &buffer, NULL));
    return buffer;
}

CDSDirectSound::CDSDirectSound() {
    stopping = false;
    device = NULL;
    primaryBuffer = NULL;
    directSound = this;
    EnableEvents(CDSEventRecord::Notify);
    RegisterEventSlot(PlaybackTimer, PlaybackPollIntervalMs, EventSlot::Periodic);
    wakeEvent = CreateEventW(NULL, FALSE, FALSE, NULL);
    if (wakeEvent == INVALID_HANDLE_VALUE)
        CDSApiException::ThrowLastError();
    Start(false);
}

void CDSDirectSound::ReleaseObject() {
    delete this;
}

IDirectSoundBuffer* CDSDirectSound::DuplicateSoundBuffer(IDirectSoundBuffer* original) {
    IDirectSoundBuffer* duplicate;
    CheckResult(device->DuplicateSoundBuffer(original, &duplicate));
    return duplicate;
}

void* __cdecl CDSDirectSound::CreateObject() {
    return new CDSDirectSound;
}
