#include "CDSApp.h"
#include "CDSException.h"
#include "CMovieView.h"
#include "CDSClassRegistry.h"
#include "GameEvent.h"

// !FUNC 0x0047c050 BEGIN
ClassRegEntry movieViewClass(CMovieView::ClassId, &dsBitmapClass, CMovieView::CreateObject);
// !FUNC 0x0047c050 END

// !FUNC 0x0047e3d0 BEGIN
// !FUNC 0x0047e3d0 END

// !FUNC 0x00422630 BEGIN
void CMovieView::StopPlayback() {
    if (player) {
        player->CDSAudioVideoPlayer_Stop();
        while (player)
            dsApp->PumpTick();
    }
}
// !FUNC 0x00422630 END

// !FUNC 0x00422840 BEGIN
void CMovieView::OnShow(uchar shown) {
    if (!shown)
        StopPlayback();
    CDSView::OnShow(shown);
}
// !FUNC 0x00422840 END

// !FUNC 0x00422860 BEGIN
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
// !FUNC 0x00422860 END

// !FUNC 0x00422a20 BEGIN
ClassRegEntry* CMovieView::GetObjectClassTable() {
    return &movieViewClass;
}
// !FUNC 0x00422a20 END

// !FUNC 0x00422a30 BEGIN
// !FUNC 0x00422a30 END

// !FUNC 0x00422a40 BEGIN
// !FUNC 0x00422a40 END

// !FUNC 0x00422a50 BEGIN
// !FUNC 0x00422a50 END

// !FUNC 0x00422a60 BEGIN
// !FUNC 0x00422a60 END

// !FUNC 0x00422cb0 BEGIN
CMovieView::~CMovieView() {}
// !FUNC 0x00422cb0 END

// !FUNC 0x00422d50 BEGIN
void CMovieView::StartPlayback(uchar loop) {
    StopPlayback();
    BroadcastPlayback(GameEvent::MovieStarted);
    player = new CDSAudioVideoPlayer;
    player->CDSAudioVideoPlayer_SetupTrack(movie, movie, this, CDSAudioPlayer::MusicChannel);
    SetImage(player->GetFrame());
    player->CDSAudioVideoPlayer_Play(loop);
}
// !FUNC 0x00422d50 END

// !FUNC 0x00422e30 BEGIN
void* CMovieView::CreateObject() {
    return new CMovieView;
}
// !FUNC 0x00422e30 END

// !FUNC 0x00422ee0 BEGIN
// !FUNC 0x00422ee0 END

// !FUNC 0x004231a0 BEGIN
void CMovieView::OnMouseDown(const int*, ushort) {
    if (movie) {
        if (player)
            StopPlayback();
        else
            StartPlayback(false);
    }
}
// !FUNC 0x004231a0 END

// !FUNC 0x004236a0 BEGIN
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
// !FUNC 0x004236a0 END

// !FUNC 0x00423787 BEGIN
// !FUNC 0x00423787 END

// !FUNC 0x004237b0 BEGIN
// !FUNC 0x004237b0 END

void CMovieView::MovieRef::Clear() {
    Reset(NULL);
}
