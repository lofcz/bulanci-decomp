#include "CDSVideoPlayer.h"

// The linker folded this getter with CDSStreamStorage_GetStreamCount at 4339C0.
int CDSVideoPlayer::TrackCount() const {
    return count;
}

// !FUNC 0x00439b90 BEGIN
/* 439B90-439BB8 00028 */
void CDSVideoPlayer::OnTimer(uint) {
    AdvanceFrame();
    if (frameIndex == stopFrame && !loop)
        TM_PauseAndStampClock();
}
// !FUNC 0x00439b90 END

// !FUNC 0x00439d10 BEGIN
/* 439D10-439D16 00006 */
uchar* CDSVideoPlayer::CDSVideoPlayer_GetTypeInfo() {
    return reinterpret_cast<uchar*>(&DAT_004b834c);
}
// !FUNC 0x00439d10 END

// !FUNC 0x00439d20 BEGIN
/* 439D20-439D28 00008 */
uchar CDSVideoPlayer::CDSVideoPlayer_DtorScalar(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00439d20 END

// !FUNC 0x00439d30 BEGIN
/* 439D30-439DF5 000C5 */
CDSVideoPlayer::~CDSVideoPlayer() { STUB_BODY(); }
// !FUNC 0x00439d30 END

// !FUNC 0x00439fc0 BEGIN
/* 439FC0-439FDE 0001E */
void* CDSVideoPlayer::CDSVideoPlayer_ScalarDeletingDtor(uchar param_1) { STUB_BODY(); return 0; }
// !FUNC 0x00439fc0 END

// !FUNC 0x00439710 BEGIN
/* 439710-43971A 0000A */
void CDSVideoPlayer::SetStopFrame(uint index) {
    stopFrame = index;
}
// !FUNC 0x00439710 END

// !FUNC 0x00439720 BEGIN
/* 439720-43972A 0000A */
void CDSVideoPlayer::TM_SetFrameDelayOverrideMs(int delayMs) {
    frameDelayOverride = delayMs;
}
// !FUNC 0x00439720 END

// !FUNC 0x00439840 BEGIN
/* 439840-43987D 0003D */
void CDSVideoPlayer::TM_PauseAndStampClock() {
    if (!paused && !(Scheduler_GetEventSlot(0)->flags & EventSlot::Suspended)) {
        pauseTime = DAT_004b3bd8;
        Scheduler_SuspendSlot(0);
        frame->BroadcastFrameTimeHint(0xffff);
    }
}
// !FUNC 0x00439840 END

// !FUNC 0x00439880 BEGIN
/* 439880-4398B0 00030 */
void CDSVideoPlayer::SuspendClock() {
    if (!paused && !(Scheduler_GetEventSlot(0)->flags & EventSlot::Suspended)) {
        pauseTime = DAT_004b3bd8;
        Scheduler_SuspendSlot(0);
    }
}
// !FUNC 0x00439880 END

// !FUNC 0x00439940 BEGIN
/* 439940-439965 00025 */
void CDSVideoPlayer::TM_Play(uchar repeat) {
    if (!paused) {
        TM_PauseAndStampClock();
        loop = repeat;
        Scheduler_ResumeSlot(0, -1);
    }
}
// !FUNC 0x00439940 END

// !FUNC 0x00439970 BEGIN
/* 439970-43998E 0001E */
void CDSVideoPlayer::ResumeClock() {
    if (!paused) {
        TM_PauseAndStampClock();
        Scheduler_ResumeSlot(0, pauseTime);
    }
}
// !FUNC 0x00439970 END

// !FUNC 0x004399b0 BEGIN
/* 4399B0-439A30 00080 */
void CDSVideoPlayer::AdvanceFrame() {
    TrackEntry* entry = &tracks[currentTrack];
    if (!paused) {
        if (frameDelayOverride == -1) {
            Scheduler_SetEventDelayMs(0, entry->track->FrameTime(frameIndex + 1) - entry->track->FrameTime(frameIndex));
        } else {
            Scheduler_SetEventDelayMs(0, frameDelayOverride);
        }
    }
    entry->track->vtable->advance(entry->track, entry, frame);
    if (++frameIndex == entry->track->frameCount)
        frameIndex = 0;
}
// !FUNC 0x004399b0 END

// !FUNC 0x00439b40 BEGIN
/* 439B40-439B81 00041 */
void CDSVideoPlayer::BeginCurrentTrackPlayback() {
    TrackEntry* entry = &tracks[currentTrack];
    entry->track->vtable->begin(entry->track, entry, frame);
    frameIndex = 0;
    if (!paused) {
        Scheduler_SetEventLastFireMs(0, -1);
        AdvanceFrame();
    }
}
// !FUNC 0x00439b40 END

// !FUNC 0x00439e00 BEGIN
/* 439E00-439E79 00079 */
void CDSVideoPlayer::AddTrackSource(void*) { STUB_BODY(); }
// !FUNC 0x00439e00 END

// !FUNC 0x00439eb0 BEGIN
/* 439EB0-439F46 00096 */
void CDSVideoPlayer::SetCurrentTrack(int track, char play) {
    TM_PauseAndStampClock();
    Track* previous = currentTrack >= 0 ? tracks[currentTrack].track : 0;
    Track* selected = tracks[track].track;
    if (!previous || selected->width != previous->width || selected->height != previous->height ||
        selected->format != previous->format) {
        CDSImage::Raster* replacement = selected->vtable->createRaster(selected);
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
/* 439C70-439D06 00096 */
CDSVideoPlayer::CDSVideoPlayer() { STUB_BODY(); }
// !FUNC 0x00439c70 END

