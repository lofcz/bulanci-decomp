#include "CGunMouse.h"

// !PROLOGUE BEGIN
#include "CDSAllocator.h"
#include "CDSApp.h"
#include "CDSFlxFile.h"
#include "Runtime.h"
#include <new>

namespace {
    struct TrackRef {
        CDSFlxFile* file;
        ~TrackRef() { file->ReleaseObject(); }
    };
}
// !PROLOGUE END

// !FUNC 0x004238e0 BEGIN
/* 4238E0-4238F2 00012 */
void CGunMouse::Deactivate() {
    active = false;
    player.TM_PauseAndStampClock();
}
// !FUNC 0x004238e0 END

// !FUNC 0x00423900 BEGIN
/* 423900-42394F 0004F */
void CGunMouse::OnMove(CDSImage::Raster*, const CDSImage::Point* delta) {
    // Erase promotes the accumulated offset at the next frame boundary.
    if (hasPendingMove) {
        pendingOffset.x += delta->x;
        pendingOffset.y += delta->y;
    } else {
        pendingOffset.x = offset.x + delta->x;
        pendingOffset.y = offset.y + delta->y;
    }
    hasPendingMove = true;
}
// !FUNC 0x00423900 END

// !FUNC 0x00423ac0 BEGIN
/* 423AC0-423AC8 00008 */
void CGunMouseCoordQueue::Clear() {
    count = 0;
}
// !FUNC 0x00423ac0 END

// !FUNC 0x00423b50 BEGIN
/* 423B50-423BC1 00071 */
void CGunMouse::Activate() {
    offset.x = 2;
    offset.y = 3;
    pendingOffset = offset;
    lastTick = DAT_004b3bd8;
    player.SetCurrentTrack(0, 1);
    player.TM_Play(0);
    active = true;
    animationReady = false;
    queue.Clear();
}
// !FUNC 0x00423b50 END

// !FUNC 0x00423bd0 BEGIN
/* 423BD0-423C1E 0004E */
void CGunMouse::OnFrameTime(CDSImage::Raster*, uint time) {
    if (ushort(time) == 0xffff) {
        // The original random-range helper uses four fractional bits.
        player.SetCurrentTrack(((Runtime::MSVCRT::_rand() * 3 * 16) / 32768) >> 4, 1);
        if (active)
            player.TM_Play(0);
    }
}
// !FUNC 0x00423bd0 END

// !FUNC 0x00424370 BEGIN
/* 424370-4243AB 0003B */
bool CGunMouseCoordQueue::Push(const CDSImage::Point& point) {
    if (count < capacity) {
        int tail = head + count;
        if (tail >= capacity)
            tail -= capacity;
        points[tail] = point;
        ++count;
        return true;
    }
    return false;
}
// !FUNC 0x00424370 END

// !FUNC 0x004243b0 BEGIN
/* 4243B0-4243F1 00041 */
bool CGunMouseCoordQueue::Pop(CDSImage::Point& point) {
    if (count) {
        const int index = head++;
        point = points[index];
        if (head == capacity)
            head = 0;
        --count;
        return true;
    }
    return false;
}
// !FUNC 0x004243b0 END

// !FUNC 0x00424400 BEGIN
/* 424400-424424 00024 */
void CDSPointArray::Construct(CDSImage::Point* first, int size) {
    while (size--) {
        new (first) CDSImage::Point;
        ++first;
    }
}
// !FUNC 0x00424400 END

// !FUNC 0x00424610 BEGIN
/* 424610-4249A7 00397 */
void CGunMouse::Draw() { STUB_BODY(); }
// !FUNC 0x00424610 END

// !FUNC 0x004249b0 BEGIN
/* 4249B0-424BC0 00210 */
void CGunMouse::Erase() { STUB_BODY(); }
// !FUNC 0x004249b0 END

// !FUNC 0x004250c0 BEGIN
/* 4250C0-425123 00063 */
void CDSPointArray::Resize(int size) {
    if (size > capacity) {
        points = static_cast<CDSImage::Point*>(DAT_004b7c94.Reallocate(points, size * sizeof(*points)));
        Construct(points + capacity, size - capacity);
        capacity = size;
    } else if (size < capacity) {
        points = static_cast<CDSImage::Point*>(DAT_004b7c94.Reallocate(points, size * sizeof(*points)));
        capacity = size;
    }
}
// !FUNC 0x004250c0 END

// !FUNC 0x004253d0 BEGIN
/* 4253D0-4253F6 00026 */
bool CGunMouseCoordQueue::Reserve(int size) {
    if (count == 0) {
        Resize(size);
        head = 0;
        return true;
    }
    return false;
}
// !FUNC 0x004253d0 END

// !FUNC 0x00425450 BEGIN
/* 425450-425458 00008 */
// Inline point storage destructor.
// !FUNC 0x00425450 END

// !FUNC 0x00425730 BEGIN
/* 425730-425846 00116 */
CGunMouse::~CGunMouse() {
    animation->Unsubscribe(this);
}
// !FUNC 0x00425730 END

// !FUNC 0x00425850 BEGIN
/* 425850-425856 00006 */
char** CGunMouse::GetObjectClassTable() {
    return reinterpret_cast<char**>(&DAT_004b393c);
}
// !FUNC 0x00425850 END

// !FUNC 0x00425860 BEGIN
/* 425860-425868 00008 */
// Compiler-generated deleting destructor for IDSReferenced.
// !FUNC 0x00425860 END

// !FUNC 0x00426060 BEGIN
/* 426060-426297 00237 */
CGunMouse::CGunMouse() {
    queue.Reserve(30);
    lastTick = DAT_004b3bd8;
    offset.Set(2, 3);
    pendingOffset = offset;

    IDSStorage* resources = static_cast<CDSApp*>(DAT_004b3b88)->resources;
    for (int i = 0; i < 3; ++i) {
        TrackRef track = { reinterpret_cast<CDSFlxFile*>(resources->GetResource(DAT_004af900[i], 0)) };
        track.file->CloseStream();
        player.AddTrackSource(static_cast<IDSVideoSource*>(track.file));
    }

    player.SetStopFrame(1);
    player.SetCurrentTrack(0, 1);
    animation = player.frame.image;
    animation.image->AddRef();
    animation->Subscribe(this);
    hasPendingMove = false;
    active = false;

    CDSRegisteredObject* dot = resources->GetResource(0x100ad, 0);
    if (dotImage.image)
        dotImage->Release();
    if (dot)
        dotImage.image = static_cast<IDSImage*>(dot->CheckedCast(DAT_004b826c));
}
// !FUNC 0x00426060 END

// !FUNC 0x004262a0 BEGIN
/* 4262A0-4262BE 0001E */
// Compiler-generated scalar deleting destructor.
// !FUNC 0x004262a0 END

// !FUNC 0x00426500 BEGIN
/* 426500-426567 00067 */
CGunMouse* CGunMouse::CreateObject() {
    return new CGunMouse;
}
// !FUNC 0x00426500 END


