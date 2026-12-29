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

// !FUNC 0x0047db60 BEGIN
ClassRegEntry directSoundClass(CDSDirectSound::ClassId, &objectClass, CDSDirectSound::CreateObject);
// !FUNC 0x0047db60 END

// !FUNC 0x0047eda0 BEGIN
// !FUNC 0x0047eda0 END

// !FUNC 0x0047db90 BEGIN
CDSInterfaceLink directSoundUpdated(&directSoundClass, &updatedInterface,
    CastClassInterface<CDSDirectSound, IDSUpdated>);
// !FUNC 0x0047db90 END

// !FUNC 0x0047edb0 BEGIN
// !FUNC 0x0047edb0 END

// !FUNC 0x0047dbc0 BEGIN
CDSInterfaceLink directSoundEventHandler(&directSoundClass, &eventHandlerInterface,
    CastClassInterface<CDSDirectSound, IDSEventHandler>);
// !FUNC 0x0047dbc0 END

// !FUNC 0x0047edc0 BEGIN
// !FUNC 0x0047edc0 END

// !FUNC 0x0047dbf0 BEGIN
CDSInterfaceLink directSoundRunnable(&directSoundClass, &runnableInterface,
    CastClassInterface<CDSDirectSound, IDSRunnable>);
// !FUNC 0x0047dbf0 END

// !FUNC 0x0047edd0 BEGIN
// !FUNC 0x0047edd0 END

CDSObject* CDSDirectSound::GetOwner() {
    return this;
}

// !FUNC 0x0043c8a0 BEGIN
ClassRegEntry* CDSDirectSound::GetObjectClassTable() {
    return &directSoundClass;
}
// !FUNC 0x0043c8a0 END

// !FUNC 0x0043ca50 BEGIN
// !FUNC 0x0043ca50 END

// !FUNC 0x0043ca60 BEGIN
// !FUNC 0x0043ca60 END

// !FUNC 0x0043ca70 BEGIN
// !FUNC 0x0043ca70 END

// !FUNC 0x0043ca80 BEGIN
// !FUNC 0x0043ca80 END

// !FUNC 0x0043cb00 BEGIN
// !FUNC 0x0043cb00 END

// !FUNC 0x0043ccb0 BEGIN
void CDSDirectSound::OnTimer(uint) {
    int refillRequests = 0;
    for (int i = activePlayers.size; i; ) {
        CDSAudioPlayer* player = static_cast<CDSAudioPlayer*>(activePlayers.entries[--i]);
        if (player->CDSAudioPlayer_OnPlaybackTick())
            ++refillRequests;
    }
    if (refillRequests)
        SetEvent(wakeEvent);
}
// !FUNC 0x0043ccb0 END

// !FUNC 0x0043cd00 BEGIN
void CDSDirectSound::Run() {
    for (;;) {
        if (WaitForSingleObject(wakeEvent, INFINITE) == WAIT_FAILED)
            CDSApiException::CDSApiException_ThrowFromGetLastError();
        if (stopping)
            return;

        CDSLockGuard guard(&audioPlayerLock);
        for (int i = activeAudioPlayers.size; i; ) {
            CDSAudioPlayer* player = static_cast<CDSAudioPlayer*>(activeAudioPlayers.entries[--i]);
            if (player->refillPending)
                player->FillDirectSoundBuffer();
        }
    }
}
// !FUNC 0x0043cd00 END

// !FUNC 0x0043cdc0 BEGIN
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
// !FUNC 0x0043cdc0 END

// !FUNC 0x0043cbc0 BEGIN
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
// !FUNC 0x0043cbc0 END

// !FUNC 0x0043c9b0 BEGIN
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
// !FUNC 0x0043c9b0 END

// !FUNC 0x0043cb20 BEGIN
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
// !FUNC 0x0043cb20 END

// !FUNC 0x0043c7c0 BEGIN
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
// !FUNC 0x0043c7c0 END

void CDSDirectSound::ReleaseObject() {
    delete this;
}

// !FUNC 0x0043c980 BEGIN
IDirectSoundBuffer* CDSDirectSound::DuplicateSoundBuffer(IDirectSoundBuffer* original) {
    IDirectSoundBuffer* duplicate;
    CheckResult(device->DuplicateSoundBuffer(original, &duplicate));
    return duplicate;
}
// !FUNC 0x0043c980 END

// !FUNC 0x0043ca90 BEGIN
void* __cdecl CDSDirectSound::CreateObject() {
    return new CDSDirectSound;
}
// !FUNC 0x0043ca90 END

