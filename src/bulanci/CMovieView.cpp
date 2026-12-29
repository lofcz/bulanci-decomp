#include "CDSApp.h"
#include "CDSException.h"
#include "CMovieView.h"
#include "CDSClassRegistry.h"
#include "GameEvent.h"
#include "GameSound.h"

ClassRegEntry CMovieView::classInfo(ClassId, &CDSBitmap::classInfo, CreateObject);

void CMovieView::StopPlayback() {
    if (player) {
        player->Stop();
        while (player)
            dsApp->PumpTick();
    }
}

void CMovieView::OnShow(bool shown) {
    if (!shown)
        StopPlayback();
    CDSView::OnShow(shown);
}

void CMovieView::OnEvent(ushort message, uint first, uint second) {
    if (message == CDSEventRecord::SoundEnded) {
        SetImage(poster);
        player->Stop();
        player->ReleaseObject();
        player = NULL;
        BroadcastPlayback(GameEvent::MovieStopped);
    } else if (message == GameEvent::MovieStarted) {
        if (EventSender(first) != this)
            StopPlayback();
    } else {
        CDSView::OnEvent(message, first, second);
    }
}

ClassRegEntry* CMovieView::GetObjectClassTable() {
    return &classInfo;
}

CMovieView::~CMovieView() {}

void CMovieView::StartPlayback(bool loop) {
    StopPlayback();
    BroadcastPlayback(GameEvent::MovieStarted);
    player = new CDSAudioVideoPlayer;
    player->SetupTrack(movie, movie, this, GameSound::MusicChannel);
    SetImage(player->GetFrame());
    player->Play(loop);
}

void* CMovieView::CreateObject() {
    return new CMovieView;
}

void CMovieView::OnMouseDown(const IDSImage::Point*, ushort) {
    if (movie) {
        if (player)
            StopPlayback();
        else
            StartPlayback(false);
    }
}

CMovieView::CMovieView(int x, int y, uint fallbackImageId, uint posterId, uint movieId)
    : CDSBitmap(x, y, NULL) {
    IDSStorage* resources = dsApp->resources;
    player = NULL;
    try {
        poster.AssignResource(resources->GetResource(posterId, NULL));
        movie.Reset(resources->GetResourceAs<CDSDsmFile>(movieId));
    } catch (CDSException* error) {
        error->ReleaseObject();
        poster.Clear();
        movie.Clear();
    }
    if (!poster)
        poster.AssignResource(resources->GetResource(fallbackImageId, NULL));
    SetImage(poster);
    EnableEvents(CDSEventRecord::Notify | CDSEventRecord::MouseEvents);
}

void CMovieView::MovieRef::Clear() {
    Reset(NULL);
}
