#pragma once

#include "CDSUpdatedItem.h"
#include "IDSEventHandler.h"
#include "CDSWorkingThread.h"
#include "CDSDSPtr.h"
#include "IDSAudioSource.h"
#include "CDSDirectXException.h"
#include <MMSystem.h>
#define DIRECTSOUND_VERSION 0x0300
#include <dxsdk_feb2007/Include/dsound.h>

#undef PlaySound

class CDSDirectSound : public CDSObject, public IDSUpdated,
                       public IDSEventHandler, public IDSRunnable, public CDSDSPtr {
    static CDSInterfaceLink updatedLink;
    static CDSInterfaceLink eventHandlerLink;
    static CDSInterfaceLink runnableLink;

    enum { PlaybackTimer = 0, PlaybackPollIntervalMs = 80 };

    static void InitWaveFormat(WAVEFORMATEX& format, ushort channels, uint sampleRate, ushort bitsPerSample);

    IDirectSound* device;
    IDirectSoundBuffer* primaryBuffer;
    IDSAudioSource::Format primaryFormat;
    bool stopping;
    HANDLE wakeEvent;
public:
    enum { ClassId = 0x49 };
    static ClassRegEntry classInfo;

    virtual CDSObject* GetOwner();
    virtual void ReleaseObject();

    CDSDirectSound();
    IDirectSoundBuffer* DuplicateSoundBuffer(IDirectSoundBuffer* original);
    IDirectSoundBuffer* CreateSoundBuffer(ushort channels, uint sampleRate, ushort bitsPerSample,
                                          uint bufferCaps, uint bufferBytes);
    static void* __cdecl CreateObject();
    bool HasAudioDevice() const { return device != 0; }

    static void CheckResult(HRESULT result) {
        if (FAILED(result))
            CDSDirectXException::ThrowFromHResult(CDSDirectXException::DirectSound, result);
    }

    virtual ClassRegEntry* GetObjectClassTable();
    ~CDSDirectSound() {
        stopping = true;
        SetEvent(wakeEvent);
        directSound = 0;
        while (!HasExited()) {}
        CloseHandle(wakeEvent);
    }
    virtual void OnTimer(uint index);
    virtual void Run();
    virtual void HandleEvent(CDSEventRecord* event);

    void InitPrimary(HWND window, ushort channels, uint sampleRate, ushort bitsPerSample);

    void StopAllAndReleaseCom();
};

STATIC_ASSERT(sizeof(WAVEFORMATEX) == 18);
STATIC_ASSERT(sizeof(DSBUFFERDESC) == 20);
STATIC_ASSERT(sizeof(CDSDirectSound) == 0x54);
