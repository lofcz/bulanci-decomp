#include "CDSAudioVideoPlayer.h"
#include "CDSClassRegistry.h"

ClassRegEntry audioVideoPlayerClass(CDSAudioVideoPlayer::ClassId, &objectClass, CDSAudioVideoPlayer::CreateObject);

void CDSAudioVideoPlayer::SetupTrack(IDSAudioSource* source, IDSVideoSource* track,
                                                        IDSEventHandler* receiver, uint channel) {
    audio->Init(source, 0, receiver, channel);
    video.AddTrackSource(track);
    video.manualPlayback = true;
    audio->video = &video;
    video.SetCurrentTrack(0, true);
    video.AdvanceFrame();
}

void CDSAudioVideoPlayer::Play(uchar loop) {
    audio->Play(loop);
}

void CDSAudioVideoPlayer::Stop() {
    audio->Stop(true);
}

CDSAudioVideoPlayer::~CDSAudioVideoPlayer() {
    Stop();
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
