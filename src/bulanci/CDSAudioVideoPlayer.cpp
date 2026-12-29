#include "CDSAudioVideoPlayer.h"
#include "CDSClassRegistry.h"

ClassRegEntry audioVideoPlayerClass(CDSAudioVideoPlayer::ClassId, &objectClass, CDSAudioVideoPlayer::CreateObject);

void CDSAudioVideoPlayer::CDSAudioVideoPlayer_SetupTrack(IDSAudioSource* source, IDSVideoSource* track,
                                                        IDSEventHandler* receiver, uint channel) {
    audio->CDSAudioPlayer_Init(source, 0, receiver, channel);
    video.AddTrackSource(track);
    video.manualPlayback = true;
    audio->video = &video;
    video.SetCurrentTrack(0, true);
    video.AdvanceFrame();
}

void CDSAudioVideoPlayer::CDSAudioVideoPlayer_Play(uchar loop) {
    audio->CDSAudioPlayer_Play(loop);
}

void CDSAudioVideoPlayer::CDSAudioVideoPlayer_Stop() {
    audio->CDSAudioPlayer_Stop(true);
}

CDSAudioVideoPlayer::~CDSAudioVideoPlayer() {
    CDSAudioVideoPlayer_Stop();
}

ClassRegEntry* CDSAudioVideoPlayer::GetObjectClassTable() {
    return &audioVideoPlayerClass;
}

CDSAudioVideoPlayer::CDSAudioVideoPlayer() {
    audio.Reset(new CDSAudioPlayer);
}

void* __cdecl CDSAudioVideoPlayer::CreateObject() {
    return new CDSAudioVideoPlayer;
}
