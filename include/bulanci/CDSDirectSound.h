#pragma once

#include "CDSUpdatedItem.h"
#include "CDSView.h"
#include "CDSWorkingThread.h"
#include "CDSDSPtr.h"
#include "IDSAudioSource.h"
#include "CDSDirectXException.h"
#include <Guiddef.h>

#define DSSCL_EXCLUSIVE 0x00000003
#define DSBCAPS_PRIMARYBUFFER 0x00000001
#define DSBCAPS_STATIC 0x00000002
#define DSBCAPS_CTRLPAN 0x00000040
#define DSBCAPS_CTRLVOLUME 0x00000080
#define DSBCAPS_GETCURRENTPOSITION2 0x00010000
#define DSBPLAY_LOOPING 0x00000001
#define DSBSTATUS_PLAYING 0x00000001
#define DSBSTATUS_BUFFERLOST 0x00000002
#define DSBSTATUS_LOOPING 0x00000004
#define DSBVOLUME_MIN (-10000)
#define DSBVOLUME_MAX 0

extern "C" {
    __declspec(dllimport) BOOL __stdcall SetEvent(HANDLE event);
    __declspec(dllimport) BOOL __stdcall CloseHandle(HANDLE handle);
}

extern CDSDirectSound* currentSound;

struct IDirectSoundBuffer;
struct tWAVEFORMATEX;
struct _DSCAPS;
struct _DSBCAPS;

struct IUnknown {
    virtual HRESULT __stdcall QueryInterface(REFIID iid, void** object) = 0;
    virtual ulong __stdcall AddRef() = 0;
    virtual ulong __stdcall Release() = 0;
};

struct DSBUFFERDESC1 {
    DWORD dwSize;
    DWORD dwFlags;
    DWORD dwBufferBytes;
    DWORD dwReserved;
    tWAVEFORMATEX* lpwfxFormat;
};

struct IDirectSound : IUnknown {
    virtual HRESULT __stdcall CreateSoundBuffer(const DSBUFFERDESC1*, IDirectSoundBuffer**, IUnknown*) = 0;
    virtual HRESULT __stdcall GetCaps(_DSCAPS*) = 0;
    virtual HRESULT __stdcall DuplicateSoundBuffer(IDirectSoundBuffer*, IDirectSoundBuffer**) = 0;
    virtual HRESULT __stdcall SetCooperativeLevel(HWND, DWORD) = 0;
    virtual HRESULT __stdcall Compact() = 0;
    virtual HRESULT __stdcall GetSpeakerConfig(DWORD*) = 0;
    virtual HRESULT __stdcall SetSpeakerConfig(DWORD) = 0;
    virtual HRESULT __stdcall Initialize(const GUID*) = 0;
};

struct IDirectSoundBuffer : IUnknown {
    virtual HRESULT __stdcall GetCaps(_DSBCAPS*) = 0;
    virtual HRESULT __stdcall GetCurrentPosition(DWORD* playCursor, DWORD* writeCursor) = 0;
    virtual HRESULT __stdcall GetFormat(tWAVEFORMATEX*, DWORD, DWORD*) = 0;
    virtual HRESULT __stdcall GetVolume(long*) = 0;
    virtual HRESULT __stdcall GetPan(long*) = 0;
    virtual HRESULT __stdcall GetFrequency(DWORD*) = 0;
    virtual HRESULT __stdcall GetStatus(DWORD*) = 0;
    virtual HRESULT __stdcall Initialize(IDirectSound*, const DSBUFFERDESC1*) = 0;
    virtual HRESULT __stdcall Lock(DWORD offset, DWORD bytes, void** data, DWORD* lockedBytes,
                                   void** wrappedData, DWORD* wrappedBytes, DWORD flags) = 0;
    virtual HRESULT __stdcall Play(DWORD reserved, DWORD priority, DWORD flags) = 0;
    virtual HRESULT __stdcall SetCurrentPosition(DWORD) = 0;
    virtual HRESULT __stdcall SetFormat(const tWAVEFORMATEX*) = 0;
    virtual HRESULT __stdcall SetVolume(long) = 0;
    virtual HRESULT __stdcall SetPan(long) = 0;
    virtual HRESULT __stdcall SetFrequency(DWORD) = 0;
    virtual HRESULT __stdcall Stop() = 0;
    virtual HRESULT __stdcall Unlock(void* data, DWORD bytes, void* wrappedData, DWORD wrappedBytes) = 0;
    virtual HRESULT __stdcall Restore() = 0;
};

class CDSDirectSound : public CDSObject, public IDSUpdated,
                       public IDSEventHandler, public IDSRunnable, public CDSDSPtr {
    enum { PlaybackTimer = 0, PlaybackPollIntervalMs = 80 };

    IDirectSound* device;
    IDirectSoundBuffer* primaryBuffer;
    IDSAudioSource::Format primaryFormat;
    bool stopping;
    HANDLE wakeEvent;
public:
    enum { ClassId = 0x49 };

    virtual CDSObject* GetOwner();
    virtual void ReleaseObject();

    CDSDirectSound();
    IDirectSoundBuffer* DuplicateSoundBuffer(IDirectSoundBuffer* original);
    IDirectSoundBuffer* CreateSoundBuffer(ushort channelCount, uint rate, ushort bits, uint flags, uint bytes);
    static void* __cdecl CreateObject();
    bool HasAudioDevice() const { return device != 0; }

    static void CheckResult(HRESULT result) {
        if (FAILED(result))
            CDSDirectXException::CDSDirectXException_ThrowFromHresult(CDSDirectXException::DirectSound, result);
    }

    virtual ClassRegEntry* GetObjectClassTable();
    ~CDSDirectSound() {
        stopping = true;
        SetEvent(wakeEvent);
        currentSound = 0;
        while (!HasExited()) {}
        CloseHandle(wakeEvent);
    }
    virtual void OnTimer(uint index);
    virtual void Run();
    virtual void CDSView_DispatchEvent(CDSEventRecord* event);

    void InitPrimary(HWND window, ushort channelCount, uint rate, ushort bits);

    void StopAllAndReleaseCom();
};

STATIC_ASSERT(sizeof(DSBUFFERDESC1) == 20);
STATIC_ASSERT(sizeof(CDSDirectSound) == 0x54);
