#include "CDSAudioPlayer.h"
extern "C" {
    __declspec(dllimport) void __stdcall EnterCriticalSection(CRITICAL_SECTION* section);
    __declspec(dllimport) void __stdcall LeaveCriticalSection(CRITICAL_SECTION* section);
}
class AudioPlayerLock {
    CRITICAL_SECTION* section;
public:
    AudioPlayerLock(CRITICAL_SECTION* lock) : section(lock) { EnterCriticalSection(lock); }
    ~AudioPlayerLock() { LeaveCriticalSection(section); }
};

// !FUNC 0x0043a4f0 BEGIN
/* 43A4F0-43A567 00077 */
CDSAudioPlayer::CDSAudioPlayer() {
    extern uint audioPlayerSharedState[4];
    input.source = 0;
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
    if (!DAT_004b8384) {
        audioPlayerSharedState[0] = 0;
        audioPlayerSharedState[1] = 0;
        audioPlayerSharedState[2] = 0;
        audioPlayerSharedState[3] = 0;
        DAT_004b8384 = 1;
    }
    volume = 100;
}
// !FUNC 0x0043a4f0 END

// !FUNC 0x0043a570 BEGIN
/* 43A570-43A576 00006 */
char** CDSAudioPlayer::GetObjectClassTable() {
    return reinterpret_cast<char**>(&DAT_004b83a0);
}
// !FUNC 0x0043a570 END

// !FUNC 0x0043a650 BEGIN
/* 43A650-43A73A 000EA */
CDSAudioPlayer::~CDSAudioPlayer() {
    extern CDynPtrArray activeAudioPlayers;
    extern CRITICAL_SECTION audioPlayerLock;
    if (registered) {
        AudioPlayerLock guard(&audioPlayerLock);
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

// !FUNC 0x0043a060 BEGIN
/* 43A060-43A0C9 00069 */
void CDSAudioPlayer::CDSAudioPlayer_ApplyEffectiveVolume(char param_1) { STUB_BODY(); }
// !FUNC 0x0043a060 END

// !FUNC 0x0043a0f0 BEGIN
/* 43A0F0-43A1E7 000F7 */
bool CDSAudioPlayer::CDSAudioPlayer_RefillDirectSoundBuffer() { STUB_BODY(); return 0; }
// !FUNC 0x0043a0f0 END

// !FUNC 0x0043a1f0 BEGIN
/* 43A1F0-43A34B 0015B */
bool CDSAudioPlayer::CDSAudioPlayer_OnPlaybackTick() { STUB_BODY(); return 0; }
// !FUNC 0x0043a1f0 END

// !FUNC 0x0043a350 BEGIN
/* 43A350-43A483 00133 */
void CDSAudioPlayer::CDSAudioPlayer_FillDirectSoundBuffer(void* param_1) { STUB_BODY(); }
// !FUNC 0x0043a350 END

// !FUNC 0x0043a4a0 BEGIN
/* 43A4A0-43A4EA 0004A */
uchar CDSAudioPlayer::CDSAudioPlayer_Stop(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0043a4a0 END

// !FUNC 0x0043a760 BEGIN
/* 43A760-43A9D0 00270 */
void CDSAudioPlayer::CDSAudioPlayer_Init(IDSAudioSource* source, uint flags, IDSEventHandler* receiver, uint channel) { STUB_BODY(); }
// !FUNC 0x0043a760 END

// !FUNC 0x0043a9d0 BEGIN
/* 43A9D0-43AA63 00093 */
uchar CDSAudioPlayer::CDSAudioPlayer_Play(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0043a9d0 END

