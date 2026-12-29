#include "CDSDirectSound.h"
#include "CDSClassRegistry.h"
#include "CDSCriticalSection.h"
#include "CDynPtrArray.h"
#include "CDSAudioPlayer.h"
#include "CDSApiException.h"
#include "CDSApp.h"
#include "GameEvent.h"

extern "C" {
    extern const CLSID CLSID_DirectSound;
    extern const IID IID_IDirectSound;
    __declspec(dllimport) HRESULT __stdcall CoCreateInstance(REFCLSID classId, IUnknown* outer, DWORD context,
                                                            REFIID iid, void** object);
    __declspec(dllimport) DWORD __stdcall WaitForSingleObject(HANDLE handle, DWORD timeout);
    __declspec(dllimport) HANDLE __stdcall CreateEventW(void*, BOOL, BOOL, const wchar_t*);
}

CDSDirectSound* currentSound;

ClassRegEntry directSoundClass(CDSDirectSound::ClassId, &objectClass, CDSDirectSound::CreateObject);

CDSInterfaceLink directSoundUpdated(&directSoundClass, &updatedInterface,
    CastClassInterface<CDSDirectSound, IDSUpdated>);

CDSInterfaceLink directSoundEventHandler(&directSoundClass, &eventHandlerInterface,
    CastClassInterface<CDSDirectSound, IDSEventHandler>);

CDSInterfaceLink directSoundRunnable(&directSoundClass, &runnableInterface,
    CastClassInterface<CDSDirectSound, IDSRunnable>);

CDSObject* CDSDirectSound::GetOwner() {
    return this;
}

ClassRegEntry* CDSDirectSound::GetObjectClassTable() {
    return &directSoundClass;
}

void CDSDirectSound::OnTimer(uint) {
    int refillRequests = 0;
    for (int i = activePlayers.size; i; ) {
        CDSAudioPlayer* player = static_cast<CDSAudioPlayer*>(activePlayers[--i]);
        if (player->CDSAudioPlayer_OnPlaybackTick())
            ++refillRequests;
    }
    if (refillRequests)
        SetEvent(wakeEvent);
}

void CDSDirectSound::Run() {
    for (;;) {
        if (WaitForSingleObject(wakeEvent, INFINITE) == WAIT_FAILED)
            CDSApiException::CDSApiException_ThrowFromGetLastError();
        if (stopping)
            return;

        CDSLockGuard guard(&audioPlayerLock);
        for (int i = activeAudioPlayers.size; i; ) {
            CDSAudioPlayer* player = static_cast<CDSAudioPlayer*>(activeAudioPlayers[--i]);
            if (player->refillPending)
                player->FillDirectSoundBuffer();
        }
    }
}

void CDSDirectSound::CDSView_DispatchEvent(CDSEventRecord* event) {
    if (event->category != CDSEventRecord::Notify || event->message != GameEvent::SoundEnded)
        return;
    CDSAudioPlayer* player = reinterpret_cast<CDSAudioPlayer*>(event->first);
    if (player->notifyOnCompletion) {
        IDSEventHandler* listener = player->receiver;
        if (listener && listener != this)
            listener->SendEvent(CDSEventRecord::Notify, GameEvent::SoundEnded, event->first, 0);
    }
    int index = activePlayers.IndexOf(player);
    if (index >= 0)
        activePlayers.RemoveRange(index, 1);
    player->ReleaseObject();
    ConsumeEvent(event);
}

void CDSDirectSound::InitPrimary(HWND window, ushort channelCount, uint rate, ushort bits) {
    primaryFormat.sampleRate = rate;
    primaryFormat.bitsPerSample = bits;
    primaryFormat.channels = channelCount;
    primaryFormat.byteLength = 0;
    if (FAILED(CoCreateInstance(CLSID_DirectSound, 0, CLSCTX_ALL, IID_IDirectSound,
                                reinterpret_cast<void**>(&device))) ||
        FAILED(device->Initialize(0))) {
        if (device)
            device->Release();
        device = 0;
        return;
    }
    if (SUCCEEDED(device->SetCooperativeLevel(window, DSSCL_EXCLUSIVE))) {
        tWAVEFORMATEX format;
        CDSApp::CDSApp_FillPCMWaveFormat(&format, channelCount, rate, bits);
        primaryBuffer = CreateSoundBuffer(channelCount, rate, bits, DSBCAPS_PRIMARYBUFFER, 0);
        if (SUCCEEDED(primaryBuffer->SetFormat(&format)) &&
            SUCCEEDED(primaryBuffer->Play(0, 0, DSBPLAY_LOOPING)))
            return;
        primaryBuffer->Release();
        primaryBuffer = 0;
    }
    device->Release();
    device = 0;
}

void CDSDirectSound::StopAllAndReleaseCom() {
    CDSAudioPlayer::StopAll();
    if (device) {
        if (primaryBuffer) {
            primaryBuffer->Release();
            primaryBuffer = 0;
        }
        device->Release();
        device = 0;
    }
}

IDirectSoundBuffer* CDSDirectSound::CreateSoundBuffer(ushort channelCount, uint rate, ushort bits, uint flags, uint bytes) {
    tWAVEFORMATEX format;
    tWAVEFORMATEX* pcm = 0;
    if (!(flags & DSBCAPS_PRIMARYBUFFER)) {
        CDSApp::CDSApp_FillPCMWaveFormat(&format, channelCount, rate, bits);
        pcm = &format;
    }
    DSBUFFERDESC1 description = {};
    description.dwSize = sizeof(description);
    description.dwFlags = flags;
    description.dwBufferBytes = bytes;
    description.lpwfxFormat = pcm;
    IDirectSoundBuffer* buffer;
    CheckResult(device->CreateSoundBuffer(&description, &buffer, 0));
    return buffer;
}

CDSDirectSound::CDSDirectSound() {
    stopping = false;
    device = 0;
    primaryBuffer = 0;
    currentSound = this;
    EnableEvents(CDSEventRecord::Notify);
    Scheduler_RegisterEventSlot(PlaybackTimer, PlaybackPollIntervalMs, EventSlot::TrackTime | EventSlot::Repeat);
    wakeEvent = CreateEventW(0, FALSE, FALSE, 0);
    if (wakeEvent == INVALID_HANDLE_VALUE)
        CDSApiException::CDSApiException_ThrowFromGetLastError();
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
