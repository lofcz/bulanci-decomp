#include "CDSAudioVideoPlayer.h"
#include "CDSAudioPlayer.h"

// !FUNC 0x0043bba0 BEGIN
/* 43BBA0-43BBED 0004D */
void CDSAudioVideoPlayer::CDSAudioVideoPlayer_SetupTrack(void* param_1, int* param_2, void* param_3, uchar* param_4) { STUB_BODY(); }
// !FUNC 0x0043bba0 END

// !FUNC 0x0043bbf0 BEGIN
/* 43BBF0-43BBF8 00008 */
void CDSAudioVideoPlayer::CDSAudioVideoPlayer_Play(uchar loop) {
    audio->CDSAudioPlayer_Play(loop);
}
// !FUNC 0x0043bbf0 END

// !FUNC 0x0043bc10 BEGIN
/* 43BC10-43BC82 00072 */
void CDSAudioVideoPlayer::CDSAudioVideoPlayer_dtor(void* param_1) { STUB_BODY(); }
// !FUNC 0x0043bc10 END

// !FUNC 0x0043bc90 BEGIN
/* 43BC90-43BC96 00006 */
uchar* CDSAudioVideoPlayer::CDSAudioVideoPlayer_GetTypeInfo() {
    return reinterpret_cast<uchar*>(&DAT_004b8468);
}
// !FUNC 0x0043bc90 END

// !FUNC 0x0043bca0 BEGIN
/* 43BCA0-43BD40 000A0 */
void* CDSAudioVideoPlayer::CDSAudioVideoPlayer_Constructor(void* param_1, int param_2) { STUB_BODY(); return 0; }
// !FUNC 0x0043bca0 END

// !FUNC 0x0043bd40 BEGIN
/* 43BD40-43BD5E 0001E */
void* CDSAudioVideoPlayer::CDSAudioVideoPlayer_ScalarDeletingDtor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x0043bd40 END

// !FUNC 0x0043bc00 BEGIN
/* 43BC00-43BC0B 0000B */
void CDSAudioVideoPlayer::CDSAudioVideoPlayer_Stop() {
    audio->CDSAudioPlayer_Stop(1);
}
// !FUNC 0x0043bc00 END

