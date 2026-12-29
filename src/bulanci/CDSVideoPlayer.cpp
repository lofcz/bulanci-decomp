#include "CDSVideoPlayer.h"
#include "CDSFlxFile.h"
#include "ODSImage.h"
#include "CDSException.h"
#include "CDSClassRegistry.h"

ClassRegEntry videoPlayerClass(CDSVideoPlayer::ClassId, &objectClass, CDSVideoPlayer::CreateObject);

CDSInterfaceLink videoPlayerUpdated(&videoPlayerClass, &updatedInterface,
    CastClassInterface<CDSVideoPlayer, IDSUpdated>);

CDSClassRegistry videoSourceInterface(IDSVideoSource::InterfaceId);

void* __cdecl CDSVideoPlayer::CreateObject() {
    return new CDSVideoPlayer;
}

int CDSVideoPlayer::TrackCount() const {
    return tracks.count;
}

int CDSVideoPlayer::FrameCount() const {
    if (currentTrack >= 0)
        return tracks[currentTrack].track->frameCount;
    return -1;
}

void CDSVideoPlayer::OnTimer(uint) {
    AdvanceFrame();
    if (nextFrame == stopFrame && !loop)
        TM_PauseAndStampClock();
}

ClassRegEntry* CDSVideoPlayer::GetObjectClassTable() {
    return &videoPlayerClass;
}

CDSVideoPlayer::~CDSVideoPlayer() {
    int i = tracks.count;
    while (i) {
        TrackEntry& entry = tracks[--i];
        entry.track->ReleaseCursor(entry.cursor);
        entry.track->ReleaseObject();
    }
}

void CDSVideoPlayer::SetStopFrame(uint index) {
    stopFrame = index;
}

void CDSVideoPlayer::TM_SetFrameDelayOverrideMs(int delayMs) {
    frameDelayOverrideMs = delayMs;
}

void CDSVideoPlayer::TM_PauseAndStampClock() {
    if (!manualPlayback && !IsSuspended()) {
        pauseTimeMs = elapsedMilliseconds;
        Scheduler_SuspendSlot(FrameTimer);
        frame->BroadcastFrameTimeHint(ODSImage::EndOfTrack);
    }
}

void CDSVideoPlayer::SuspendClock() {
    if (!manualPlayback && !IsSuspended()) {
        pauseTimeMs = elapsedMilliseconds;
        Scheduler_SuspendSlot(FrameTimer);
    }
}

void CDSVideoPlayer::TM_Play(uchar repeat) {
    if (!manualPlayback) {
        TM_PauseAndStampClock();
        loop = repeat;
        Scheduler_ResumeSlot(FrameTimer, EventSlot::Now);
    }
}

void CDSVideoPlayer::ResumeClock() {
    if (!manualPlayback) {
        TM_PauseAndStampClock();
        Scheduler_ResumeSlot(FrameTimer, pauseTimeMs);
    }
}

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

void CDSVideoPlayer::SeekToFrame(int index) {
    int next = index + 1;
    if (next >= static_cast<int>(tracks[currentTrack].track->frameCount))
        next = 0;
    while (next != CurrentFrame())
        AdvanceFrame();
}

void CDSVideoPlayer::BeginCurrentTrackPlayback() {
    TrackEntry& entry = tracks[currentTrack];
    entry.track->ResetCursor(&entry.cursor, frame);
    nextFrame = 0;
    if (!manualPlayback) {
        Scheduler_SetEventLastFireMs(FrameTimer, EventSlot::Now);
        AdvanceFrame();
    }
}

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

CDSVideoPlayer::CDSVideoPlayer() {
    manualPlayback = false;
    currentTrack = CDSTrackVector::NotFound;
    stopFrame = 0;
    pauseTimeMs = EventSlot::Now;
    frameDelayOverrideMs = UseTrackTiming;
    Scheduler_RegisterEventSlot(FrameTimer, 0, EventSlot::Suspended | EventSlot::TrackTime | EventSlot::Repeat);
}
