#include "CDSVideoPlayer.h"
#include "CDSApp.h"
#include "IDSVideoSource.h"
#include "ODSImage.h"
#include "CDSException.h"
#include "CDSClassRegistry.h"

ClassRegEntry CDSVideoPlayer::classInfo(ClassId, &CDSObject::classInfo, CreateObject);

CDSInterfaceLink videoPlayerUpdated(&CDSVideoPlayer::classInfo, &IDSUpdated::interfaceInfo,
    CastClassInterface<CDSVideoPlayer, IDSUpdated>);

CDSClassRegistry IDSVideoSource::interfaceInfo(InterfaceId);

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
        Pause();
}

ClassRegEntry* CDSVideoPlayer::GetObjectClassTable() {
    return &classInfo;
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

void CDSVideoPlayer::SetFrameDelayMs(int delayMs) {
    frameDelayOverrideMs = delayMs;
}

void CDSVideoPlayer::Pause() {
    if (!manualPlayback && !IsSuspended()) {
        pauseTimeMs = CDSApp::GetElapsedTime();
        SuspendSlot(FrameTimer);
        frame->BroadcastFrameTimeHint(ODSImage::EndOfTrack);
    }
}

void CDSVideoPlayer::SuspendClock() {
    if (!manualPlayback && !IsSuspended()) {
        pauseTimeMs = CDSApp::GetElapsedTime();
        SuspendSlot(FrameTimer);
    }
}

void CDSVideoPlayer::Play(uchar repeat) {
    if (!manualPlayback) {
        Pause();
        loop = repeat;
        ResumeSlot(FrameTimer, EventSlot::Now);
    }
}

void CDSVideoPlayer::ResumeClock() {
    if (!manualPlayback) {
        Pause();
        ResumeSlot(FrameTimer, pauseTimeMs);
    }
}

void CDSVideoPlayer::AdvanceFrame() {
    TrackEntry& entry = tracks[currentTrack];
    if (!manualPlayback) {
        if (frameDelayOverrideMs == UseTrackTiming) {
            uint duration = entry.track->FrameTime(nextFrame + 1) - entry.track->FrameTime(nextFrame);
            SetEventDelayMs(FrameTimer, duration);
        } else {
            SetEventDelayMs(FrameTimer, frameDelayOverrideMs);
        }
    }
    entry.track->DecodeFrame(entry.cursor, frame);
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
    entry.track->ResetCursor(entry.cursor, frame);
    nextFrame = 0;
    if (!manualPlayback) {
        SetEventLastFireMs(FrameTimer, EventSlot::Now);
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
    Pause();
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
    RegisterEventSlot(FrameTimer, 0, EventSlot::Suspended | EventSlot::TrackTime | EventSlot::Repeat);
}
