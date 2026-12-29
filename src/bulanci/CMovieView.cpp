#include "CDSApp.h"
#include "CDSException.h"
#include "CMovieView.h"
#include "CDSClassRegistry.h"
#include "GameEvent.h"

ClassRegEntry movieViewClass(CMovieView::ClassId, &dsBitmapClass, CMovieView::CreateObject);

void CMovieView::StopPlayback() {
    if (player) {
        player->CDSAudioVideoPlayer_Stop();
        while (player)
            dsApp->PumpTick();
    }
}

void CMovieView::OnShow(uchar shown) {
    if (!shown)
        StopPlayback();
    CDSView::OnShow(shown);
}

void CMovieView::OnEvent(ushort message, uint first, uint second) {
    if (message == GameEvent::SoundEnded) {
        SetImage(poster);
        player->CDSAudioVideoPlayer_Stop();
        player->ReleaseObject();
        player = NULL;
        BroadcastPlayback(GameEvent::MovieStopped);
    } else if (message == GameEvent::MovieStarted) {
        if (first != reinterpret_cast<uint>(this))
            StopPlayback();
    } else {
        CDSView::OnEvent(message, first, second);
    }
}

ClassRegEntry* CMovieView::GetObjectClassTable() {
    return &movieViewClass;
}

CMovieView::~CMovieView() {}

void CMovieView::StartPlayback(uchar loop) {
    StopPlayback();
    BroadcastPlayback(GameEvent::MovieStarted);
    player = new CDSAudioVideoPlayer;
    player->CDSAudioVideoPlayer_SetupTrack(movie, movie, this, CDSAudioPlayer::MusicChannel);
    SetImage(player->GetFrame());
    player->CDSAudioVideoPlayer_Play(loop);
}

void* CMovieView::CreateObject() {
    return new CMovieView;
}

void CMovieView::OnMouseDown(const int*, ushort) {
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
        movie.Reset(static_cast<CDSDsmFile*>(resources->GetResource(movieId, NULL)));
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
