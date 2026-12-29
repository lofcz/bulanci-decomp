#include "CGunMouse.h"

// !PROLOGUE BEGIN
#include "CDSClassRegistry.h"
#include "CDSAllocator.h"
#include "CDSApp.h"
#include "CDSFlxFile.h"
#include <stdlib.h>
#include <new>

// Animation tracks in the order expected by the mouse player.
uint DAT_004af900[3] = { 0x1010b, 0x1010a, 0x10109 };

namespace {
    struct TrackRef {
        CDSFlxFile* file;
        ~TrackRef() {
            if (file)
                file->ReleaseObject();
        }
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
    dotReady = false;
    queue.Clear();
}
// !FUNC 0x00423b50 END

// !FUNC 0x00423bd0 BEGIN
/* 423BD0-423C1E 0004E */
void CGunMouse::OnFrameTime(CDSImage::Raster*, uint time) {
    if (ushort(time) == 0xffff) {
        // The original random-range helper uses four fractional bits.
        player.SetCurrentTrack(((rand() * 3 * 16) / 32768) >> 4, 1);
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
void CGunMouse::Draw() {
    CDSApp* app = static_cast<CDSApp*>(DAT_004b3b88);
    cursor.Set(app->mousePosition);
    const IDSImage::Point screen(app->GetBounds().right, app->GetBounds().bottom);
    const IDSImage::Point& size = crosshair->dimensions;
    IDSImage* surface = app->GetBackBuffer();
    CDSRect crosshairArea;
    CDSRect row(0, cursor.y, screen.x, cursor.y + 1);
    CDSRect column(cursor.x, 0, cursor.x + 1, screen.y);
    crosshairArea.SetOrigin(cursor.x - size.x / 2, cursor.y - size.y / 2);
    crosshairArea.SetSize(size);

    if (!savedRow.GetColorPlane()) {
        savedRow.CDSImage_Allocate(screen.x, 1, app->GetDisplayFormat(), 0, -1);
        savedColumn.CDSImage_Allocate(1, screen.y, app->GetDisplayFormat(), 0, -1);
        savedCrosshair.CDSImage_Allocate(size.x, size.y, app->GetDisplayFormat(), 0, -1);
    }

    // At most one sample per draw. The red dot follows the oldest sample.
    if (lastTick + SamplePeriodMs <= DAT_004b3bd8) {
        lastTick += SamplePeriodMs;
        queue.Push(cursor);
    }
    if (queue.count == TrailLength) {
        if (!savedDot.GetColorPlane()) {
            const IDSImage::Point& frame = dotAnimation->dimensions;
            savedDot.CDSImage_Allocate(frame.x, frame.y, app->GetDisplayFormat(), 0, -1);
        }
        queue.Pop(delayed);
        dotReady = true;
    }
    if (dotReady) {
        const IDSImage::Point& frame = dotAnimation->dimensions;
        CDSRect area(0, 0, 0, 0);
        area.left = delayed.x - frame.x / 2 + offset.x;
        area.top = delayed.y - frame.y / 2 + offset.y;
        const CDSRect::Corner& origin = area.TopLeft();
        area.SetCorner(origin.x + savedDot.dimensions.x, origin.y + savedDot.dimensions.y);
        savedDot.BlitDispatch(0, app->GetBackBuffer(), &area, 0);
        app->GetBackBuffer()->BlitDispatch(&area, dotAnimation, 0, 0);
        app->CDSApp_AddDirtyRect(&area);
    }

    savedRow.BlitDispatch(0, app->GetBackBuffer(), &row, 0);
    savedColumn.BlitDispatch(0, app->GetBackBuffer(), &column, 0);
    savedCrosshair.BlitDispatch(0, app->GetBackBuffer(), &crosshairArea, 0);
    surface->DrawHorizontalLine(row.left, row.top, crosshairArea.left, 0xff0000, 0x808080);
    surface->DrawHorizontalLine(crosshairArea.right, row.top, row.right, 0xff0000, 0x808080);
    surface->DrawVerticalLine(column.left, column.top, crosshairArea.top, 0xff0000, 0x808080);
    surface->DrawVerticalLine(column.left, crosshairArea.bottom, column.bottom, 0xff0000, 0x808080);
    surface->BlitDispatch(&crosshairArea, crosshair, 0, 0);
    app->CDSApp_AddDirtyRect(&row);
    app->CDSApp_AddDirtyRect(&column);
    app->CDSApp_AddDirtyRect(&crosshairArea);
}
// !FUNC 0x00424610 END

// !FUNC 0x004249b0 BEGIN
/* 4249B0-424BC0 00210 */
void CGunMouse::Erase() {
    CDSApp* app = static_cast<CDSApp*>(DAT_004b3b88);
    const IDSImage::Point screen(app->GetBounds().right, app->GetBounds().bottom);
    const IDSImage::Point& size = crosshair->dimensions;
    CDSRect crosshairArea;
    CDSRect row(0, cursor.y, screen.x, cursor.y + 1);
    CDSRect column(cursor.x, 0, cursor.x + 1, screen.y);
    crosshairArea.SetOrigin(cursor.x - size.x / 2, cursor.y - size.y / 2);
    crosshairArea.SetSize(size);

    app->GetBackBuffer()->BlitDispatch(&row, &savedRow, 0, 0);
    app->GetBackBuffer()->BlitDispatch(&column, &savedColumn, 0, 0);
    app->GetBackBuffer()->BlitDispatch(&crosshairArea, &savedCrosshair, 0, 0);
    app->CDSApp_AddDirtyRect(&row);
    app->CDSApp_AddDirtyRect(&column);
    app->CDSApp_AddDirtyRect(&crosshairArea);

    if (dotReady) {
        const IDSImage::Point& frame = dotAnimation->dimensions;
        CDSRect area(0, 0, 0, 0);
        area.left = delayed.x - frame.x / 2 + offset.x;
        area.top = delayed.y - frame.y / 2 + offset.y;
        const CDSRect::Corner& origin = area.TopLeft();
        area.SetCorner(origin.x + savedDot.dimensions.x, origin.y + savedDot.dimensions.y);
        app->GetBackBuffer()->BlitDispatch(&area, &savedDot, 0, 0);
        app->CDSApp_AddDirtyRect(&area);
        offset = pendingOffset;
        hasPendingMove = false;
    }
}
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
    dotAnimation->Unsubscribe(this);
}
// !FUNC 0x00425730 END

// !FUNC 0x00425850 BEGIN
/* 425850-425856 00006 */
ClassRegEntry* CGunMouse::GetObjectClassTable() {
    return &DAT_004b393c;
}
// !FUNC 0x00425850 END

// !FUNC 0x00425860 BEGIN
/* 425860-425868 00008 */
// Compiler-generated deleting destructor for IDSReferenced.
// !FUNC 0x00425860 END

// !FUNC 0x00426060 BEGIN
/* 426060-426297 00237 */
CGunMouse::CGunMouse() {
    queue.Reserve(TrailLength);
    lastTick = DAT_004b3bd8;
    offset.Set(2, 3);
    pendingOffset = offset;

    IDSStorage* resources = static_cast<CDSApp*>(DAT_004b3b88)->resources;
    for (int i = 0; i < 3; ++i) {
        TrackRef track = { static_cast<CDSFlxFile*>(resources->GetResource(DAT_004af900[i], 0)) };
        track.file->CloseStream();
        player.AddTrackSource(static_cast<IDSVideoSource*>(track.file));
    }

    player.SetStopFrame(1);
    player.SetCurrentTrack(0, 1);
    dotAnimation = player.frame.image;
    dotAnimation.image->AddRef();
    dotAnimation->Subscribe(this);
    hasPendingMove = false;
    active = false;

    CDSObject* crosshairResource = resources->GetResource(0x100ad, 0);
    if (crosshair.image)
        crosshair->Release();
    if (crosshairResource)
        crosshair.image = static_cast<IDSImage*>(crosshairResource->CheckedCast(DAT_004b8268.id));
}
// !FUNC 0x00426060 END

// !FUNC 0x004262a0 BEGIN
/* 4262A0-4262BE 0001E */
// Compiler-generated scalar deleting destructor.
// !FUNC 0x004262a0 END

// !FUNC 0x00426500 BEGIN
/* 426500-426567 00067 */
void* __cdecl CGunMouse::CreateObject() {
    return new CGunMouse;
}
// !FUNC 0x00426500 END

// !FUNC 0x0047c0b0 BEGIN
ClassRegEntry DAT_004b393c(0x7d1, &DAT_004b3b54, CGunMouse::CreateObject);
// !FUNC 0x0047c0b0 END

// !FUNC 0x0047e3f0 BEGIN
// Compiler-generated cleanup for DAT_004b393c.
// !FUNC 0x0047e3f0 END
