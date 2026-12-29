#include "CDSAudioVideoPlayer.h"
#include "CDSClassRegistry.h"

// !FUNC 0x0047da70 BEGIN
ClassRegEntry audioVideoPlayerClass(0x4a, &DAT_004b7bfc, CDSAudioVideoPlayer::CreateObject);
// !FUNC 0x0047da70 END

// !FUNC 0x0047ed50 BEGIN
// VC8 generates the cleanup for audioVideoPlayerClass.
// !FUNC 0x0047ed50 END

// !FUNC 0x0043bba0 BEGIN
void CDSAudioVideoPlayer::CDSAudioVideoPlayer_SetupTrack(IDSAudioSource* source, IDSVideoSource* track,
                                                        IDSEventHandler* receiver, uint channel) {
    audio->CDSAudioPlayer_Init(source, 0, receiver, channel);
    video.AddTrackSource(track);
    video.paused = 1;
    audio->video = &video;
    video.SetCurrentTrack(0, 1);
    video.AdvanceFrame();
}
// !FUNC 0x0043bba0 END

// !FUNC 0x0043bbf0 BEGIN
void CDSAudioVideoPlayer::CDSAudioVideoPlayer_Play(uchar loop) {
    audio->CDSAudioPlayer_Play(loop);
}
// !FUNC 0x0043bbf0 END

// !FUNC 0x0043bc00 BEGIN
void CDSAudioVideoPlayer::CDSAudioVideoPlayer_Stop() {
    audio->CDSAudioPlayer_Stop(1);
}
// !FUNC 0x0043bc00 END

// !FUNC 0x0043bc10 BEGIN
CDSAudioVideoPlayer::~CDSAudioVideoPlayer() {
    CDSAudioVideoPlayer_Stop();
}
// !FUNC 0x0043bc10 END

// !FUNC 0x0043bc90 BEGIN
char** CDSAudioVideoPlayer::GetObjectClassTable() {
    return reinterpret_cast<char**>(&audioVideoPlayerClass);
}
// !FUNC 0x0043bc90 END

// !FUNC 0x0043bca0 BEGIN
CDSAudioVideoPlayer::CDSAudioVideoPlayer() {
    audio = new CDSAudioPlayer;
}
// !FUNC 0x0043bca0 END

// !FUNC 0x0043bd40 BEGIN
// VC8 generates the scalar deleting destructor.
// !FUNC 0x0043bd40 END

// !FUNC 0x0043bd60 BEGIN
void* __cdecl CDSAudioVideoPlayer::CreateObject() {
    return new CDSAudioVideoPlayer;
}
// !FUNC 0x0043bd60 END

