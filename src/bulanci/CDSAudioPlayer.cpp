#include "CDSAudioPlayer.h"

// !FUNC 0x0043a4f0 BEGIN
/* 43A4F0-43A567 00077 */
CDSAudioPlayer* CDSAudioPlayer::CDSAudioPlayer_ctor() {
    extern const void* const audioPlayerVtable[];
    extern const void* const audioPlayerRefVtable[];
    extern uint audioPlayerSharedState[4];
    refs = 1;
    vtable = audioPlayerVtable;
    refVtable = audioPlayerRefVtable;
    source = 0;
    state = 0;
    soundBuffer = 0;
    context = 0;
    bytesRead = 0;
    flags[0] = 0;
    flags[4] = 0;
    flags[1] = 1;
    flags[5] = 0;
    flags[6] = 0;
    flags[2] = 0;
    flags[3] = 0;
    counters[2] = 0;
    counters[3] = 0;
    counters[0] = 0;
    counters[1] = 0;
    if (!DAT_004b8384) {
        audioPlayerSharedState[0] = 0;
        audioPlayerSharedState[1] = 0;
        audioPlayerSharedState[2] = 0;
        audioPlayerSharedState[3] = 0;
        DAT_004b8384 = 1;
    }
    volume = 100;
    return this;
}
// !FUNC 0x0043a4f0 END

// !FUNC 0x0043a570 BEGIN
/* 43A570-43A576 00006 */
uchar* CDSAudioPlayer::CDSAudioPlayer_GetTypeInfo() {
    return reinterpret_cast<uchar*>(&DAT_004b83a0);
}
// !FUNC 0x0043a570 END

// !FUNC 0x0043a580 BEGIN
/* 43A580-43A588 00008 */
uchar CDSAudioPlayer::CDSAudioPlayer_ScalarDeletingDtor_thunk_Sub4(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0043a580 END

// !FUNC 0x0043a650 BEGIN
/* 43A650-43A73A 000EA */
void CDSAudioPlayer::CDSAudioPlayer_dtor(uchar param_1) { STUB_BODY(); }
// !FUNC 0x0043a650 END

// !FUNC 0x0043a740 BEGIN
/* 43A740-43A75E 0001E */
void* CDSAudioPlayer::CDSAudioPlayer_ScalarDeletingDtor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0043a740 END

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
void CDSAudioPlayer::CDSAudioPlayer_Init(IDSAudioSource* param_1, uint param_2, void* param_3, uchar* param_4) { STUB_BODY(); }
// !FUNC 0x0043a760 END

// !FUNC 0x0043a9d0 BEGIN
/* 43A9D0-43AA63 00093 */
uchar CDSAudioPlayer::CDSAudioPlayer_Play(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0043a9d0 END

