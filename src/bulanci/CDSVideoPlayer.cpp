#include "CDSVideoPlayer.h"
#include "CDSFlxFile.h"
#include "ODSImage.h"
#include "CDSException.h"
#include "CDSClassRegistry.h"

// !FUNC 0x0047d750 BEGIN
ClassRegEntry videoPlayerClass(CDSVideoPlayer::ClassId, &objectClass, CDSVideoPlayer::CreateObject);
// !FUNC 0x0047d750 END

// !FUNC 0x0047ec00 BEGIN
// !FUNC 0x0047ec00 END

// !FUNC 0x0047d780 BEGIN
CDSInterfaceLink videoPlayerUpdated(&videoPlayerClass, &updatedInterface,
    CastClassInterface<CDSVideoPlayer, IDSUpdated>);
// !FUNC 0x0047d780 END

// !FUNC 0x0047ec10 BEGIN
// !FUNC 0x0047ec10 END

// !FUNC 0x0047d7b0 BEGIN
CDSClassRegistry videoSourceInterface(IDSVideoSource::InterfaceId);
// !FUNC 0x0047d7b0 END

// !FUNC 0x0047ec20 BEGIN
// !FUNC 0x0047ec20 END

// !FUNC 0x00439f50 BEGIN
void* __cdecl CDSVideoPlayer::CreateObject() {
    return new CDSVideoPlayer;
}
// !FUNC 0x00439f50 END

// !FUNC 0x00439bc0 BEGIN
// !FUNC 0x00439bc0 END

int CDSVideoPlayer::TrackCount() const {
    return tracks.count;
}

// !FUNC 0x00439990 BEGIN
int CDSVideoPlayer::FrameCount() const {
    if (currentTrack >= 0)
        return tracks[currentTrack].track->frameCount;
    return -1;
}
// !FUNC 0x00439990 END

// !FUNC 0x00439b90 BEGIN
void CDSVideoPlayer::OnTimer(uint) {
    AdvanceFrame();
    if (nextFrame == stopFrame && !loop)
        TM_PauseAndStampClock();
}
// !FUNC 0x00439b90 END

// !FUNC 0x00439d10 BEGIN
ClassRegEntry* CDSVideoPlayer::GetObjectClassTable() {
    return &videoPlayerClass;
}
// !FUNC 0x00439d10 END

// !FUNC 0x00439d20 BEGIN
// !FUNC 0x00439d20 END

// !FUNC 0x00439d30 BEGIN
CDSVideoPlayer::~CDSVideoPlayer() {
    int i = tracks.count;
    while (i) {
        TrackEntry& entry = tracks[--i];
        entry.track->ReleaseCursor(entry.cursor);
        entry.track->ReleaseObject();
    }
}
// !FUNC 0x00439d30 END

// !FUNC 0x00439fc0 BEGIN
// !FUNC 0x00439fc0 END

// !FUNC 0x00439710 BEGIN
void CDSVideoPlayer::SetStopFrame(uint index) {
    stopFrame = index;
}
// !FUNC 0x00439710 END

// !FUNC 0x00439720 BEGIN
void CDSVideoPlayer::TM_SetFrameDelayOverrideMs(int delayMs) {
    frameDelayOverrideMs = delayMs;
}
// !FUNC 0x00439720 END

// !FUNC 0x00439840 BEGIN
void CDSVideoPlayer::TM_PauseAndStampClock() {
    if (!manualPlayback && !IsSuspended()) {
        pauseTimeMs = elapsedMilliseconds;
        Scheduler_SuspendSlot(FrameTimer);
        frame->BroadcastFrameTimeHint(ODSImage::EndOfTrack);
    }
}
// !FUNC 0x00439840 END

// !FUNC 0x00439880 BEGIN
void CDSVideoPlayer::SuspendClock() {
    if (!manualPlayback && !IsSuspended()) {
        pauseTimeMs = elapsedMilliseconds;
        Scheduler_SuspendSlot(FrameTimer);
    }
}
// !FUNC 0x00439880 END

// !FUNC 0x00439940 BEGIN
void CDSVideoPlayer::TM_Play(uchar repeat) {
    if (!manualPlayback) {
        TM_PauseAndStampClock();
        loop = repeat;
        Scheduler_ResumeSlot(FrameTimer, EventSlot::Now);
    }
}
// !FUNC 0x00439940 END

// !FUNC 0x00439970 BEGIN
void CDSVideoPlayer::ResumeClock() {
    if (!manualPlayback) {
        TM_PauseAndStampClock();
        Scheduler_ResumeSlot(FrameTimer, pauseTimeMs);
    }
}
// !FUNC 0x00439970 END

// !FUNC 0x004399b0 BEGIN
void CDSVideoPlayer::AdvanceFrame() {
    TrackEntry& entry = tracks[currentTrack];
    if (!manualPlayback) {
        if (frameDelayOverrideMs == UseTrackTiming) {
            uint duration = entry.track->FrameTime(nextFrame + 1) - entry.track->FrameTime(nextFrame);
            Scheduler_SetEventDelayMs(FrameTimer, duration);
        } else {
            Scheduler_SetEventDelayMs(FrameTimer, frameDelayOverrideMs);
        }
    }
    entry.track->DecodeFrame(&entry.cursor, frame);
    if (++nextFrame == entry.track->frameCount)
        nextFrame = 0;
}
// !FUNC 0x004399b0 END

// !FUNC 0x00439a30 BEGIN
void CDSVideoPlayer::SeekToFrame(int index) {
    int next = index + 1;
    if (next >= static_cast<int>(tracks[currentTrack].track->frameCount))
        next = 0;
    while (next != CurrentFrame())
        AdvanceFrame();
}
// !FUNC 0x00439a30 END

// !FUNC 0x00439b40 BEGIN
void CDSVideoPlayer::BeginCurrentTrackPlayback() {
    TrackEntry& entry = tracks[currentTrack];
    entry.track->ResetCursor(&entry.cursor, frame);
    nextFrame = 0;
    if (!manualPlayback) {
        Scheduler_SetEventLastFireMs(FrameTimer, EventSlot::Now);
        AdvanceFrame();
    }
}
// !FUNC 0x00439b40 END

// !FUNC 0x00439e00 BEGIN
void CDSVideoPlayer::AddTrackSource(IDSVideoSource* source) {
    source->AddRef();
    TrackEntry entry;
    bool cursorCreated = false;
    try {
        entry.track = source;
        entry.cursor = source->CreateCursor();
        cursorCreated = true;
        tracks.Add(entry, 0, true);
    } catch (CDSException*) {
        if (cursorCreated)
            source->ReleaseCursor(entry.cursor);
        source->Release();
        throw;
    }
}
// !FUNC 0x00439e00 END

// !FUNC 0x00439eb0 BEGIN
void CDSVideoPlayer::SetCurrentTrack(int track, char play) {
    TM_PauseAndStampClock();
    IDSVideoSource* previous = currentTrack >= 0 ? tracks[currentTrack].track : 0;
    IDSVideoSource* selected = tracks[track].track;
    if (!previous || selected->dimensions != previous->dimensions || selected->format != previous->format) {
        IDSImage* replacement = selected->CreateBoundClone();
        if (frame) {
            frame->NotifySubscribersOnTrackSwitch(replacement);
            frame = 0;
        }
        frame = replacement;
    }
    currentTrack = track;
    if (play)
        BeginCurrentTrackPlayback();
}
// !FUNC 0x00439eb0 END

// !FUNC 0x00439c70 BEGIN
CDSVideoPlayer::CDSVideoPlayer() {
    manualPlayback = false;
    currentTrack = CDSTrackVector::NotFound;
    stopFrame = 0;
    pauseTimeMs = EventSlot::Now;
    frameDelayOverrideMs = UseTrackTiming;
    Scheduler_RegisterEventSlot(FrameTimer, 0, EventSlot::Suspended | EventSlot::TrackTime | EventSlot::Repeat);
}
// !FUNC 0x00439c70 END

