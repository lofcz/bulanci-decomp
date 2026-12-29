#include "CDSAudioVideoPlayer.h"
#include "CDSClassRegistry.h"

DS_IMPLEMENT_CLASS(CDSAudioVideoPlayer, CDSObject);

void CDSAudioVideoPlayer::SetupTrack(IDSAudioSource* source, IDSVideoSource* track, IDSEventHandler* receiver,
                                     uint channel) {
    audio->Init(source, 0, receiver, channel);
    video.AddTrackSource(track);
    video.manualPlayback = true;
    audio->video = &video;
    video.SetCurrentTrack(0, true);
    video.AdvanceFrame();
}

void CDSAudioVideoPlayer::Play(bool loop) {
    audio->Play(loop);
}

void CDSAudioVideoPlayer::Stop() {
    audio->Stop(true);
}

CDSAudioVideoPlayer::~CDSAudioVideoPlayer() {
    Stop();
}

CDSAudioVideoPlayer::CDSAudioVideoPlayer() {
    audio.Reset(new CDSAudioPlayer);
}
