#include "CGunMouse.h"

// !PROLOGUE BEGIN
#include "CDSClassRegistry.h"
#include "CDSAllocator.h"
#include "CDSApp.h"
#include "CDSFlxFile.h"
#include <stdlib.h>
#include <new>

uint DAT_004af900[3] = { 0x1010b, 0x1010a, 0x10109 };
enum { DotTrackCount = sizeof(DAT_004af900) / sizeof(DAT_004af900[0]) };

// !PROLOGUE END

// !FUNC 0x004238e0 BEGIN
void CGunMouse::Deactivate() {
    active = false;
    player.TM_PauseAndStampClock();
}
// !FUNC 0x004238e0 END

// !FUNC 0x00423900 BEGIN
void CGunMouse::OnMove(CDSImage::Raster*, const CDSImage::Point* delta) {
    if (hasPendingMove) {
        pendingOffset.x += delta->x;
        pendingOffset.y += delta->y;
    } else {
        pendingOffset.x = dotOffset.x + delta->x;
        pendingOffset.y = dotOffset.y + delta->y;
    }
    hasPendingMove = true;
}
// !FUNC 0x00423900 END

// !FUNC 0x00423ac0 BEGIN
void CGunMouseCoordQueue::Clear() {
    count = 0;
}
// !FUNC 0x00423ac0 END

// !FUNC 0x00423b50 BEGIN
void CGunMouse::Activate() {
    dotOffset.Set(OriginX, OriginY);
    pendingOffset = dotOffset;
    lastSampleMs = DAT_004b3bd8;
    player.SetCurrentTrack(0, true);
    player.TM_Play(false);
    active = true;
    dotReady = false;
    trail.Clear();
}
// !FUNC 0x00423b50 END

// !FUNC 0x00423bd0 BEGIN
void CGunMouse::OnFrameTime(CDSImage::Raster*, ushort time) {
    if (time == ODSImage::EndOfTrack) {
        player.SetCurrentTrack((rand() * DotTrackCount * 16 / (RAND_MAX + 1)) >> 4, true);
        if (active)
            player.TM_Play(false);
    }
}
// !FUNC 0x00423bd0 END

// !FUNC 0x00424370 BEGIN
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
void CDSPointArray::Construct(CDSImage::Point* first, int size) {
    while (size--) {
        new (first) CDSImage::Point;
        ++first;
    }
}
// !FUNC 0x00424400 END

// !FUNC 0x00424610 BEGIN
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

    if (lastSampleMs + SamplePeriodMs <= DAT_004b3bd8) {
        lastSampleMs += SamplePeriodMs;
        trail.Push(cursor);
    }
    if (trail.count == TrailLength) {
        if (!savedDot.GetColorPlane()) {
            const IDSImage::Point& frame = dotAnimation->dimensions;
            savedDot.CDSImage_Allocate(frame.x, frame.y, app->GetDisplayFormat(), 0, -1);
        }
        trail.Pop(dotPosition);
        dotReady = true;
    }
    if (dotReady) {
        const IDSImage::Point& frame = dotAnimation->dimensions;
        CDSRect area(0, 0, 0, 0);
        SetDotOrigin(area, frame);
        const CDSRect::Corner& origin = area.TopLeft();
        area.SetCorner(origin.x + savedDot.dimensions.x, origin.y + savedDot.dimensions.y);
        savedDot.BlitDispatch(NULL, app->GetBackBuffer(), &area, NULL);
        app->GetBackBuffer()->BlitDispatch(&area, dotAnimation, NULL, NULL);
        app->CDSApp_AddDirtyRect(&area);
    }

    savedRow.BlitDispatch(NULL, app->GetBackBuffer(), &row, NULL);
    savedColumn.BlitDispatch(NULL, app->GetBackBuffer(), &column, NULL);
    savedCrosshair.BlitDispatch(NULL, app->GetBackBuffer(), &crosshairArea, NULL);
    surface->DrawHorizontalLine(row.left, row.top, crosshairArea.left, SightColor, SightOpacity);
    surface->DrawHorizontalLine(crosshairArea.right, row.top, row.right, SightColor, SightOpacity);
    surface->DrawVerticalLine(column.left, column.top, crosshairArea.top, SightColor, SightOpacity);
    surface->DrawVerticalLine(column.left, crosshairArea.bottom, column.bottom, SightColor, SightOpacity);
    surface->BlitDispatch(&crosshairArea, crosshair, NULL, NULL);
    app->CDSApp_AddDirtyRect(&row);
    app->CDSApp_AddDirtyRect(&column);
    app->CDSApp_AddDirtyRect(&crosshairArea);
}
// !FUNC 0x00424610 END

// !FUNC 0x004249b0 BEGIN
void CGunMouse::Erase() {
    CDSApp* app = static_cast<CDSApp*>(DAT_004b3b88);
    const IDSImage::Point screen(app->GetBounds().right, app->GetBounds().bottom);
    const IDSImage::Point& size = crosshair->dimensions;
    CDSRect crosshairArea;
    CDSRect row(0, cursor.y, screen.x, cursor.y + 1);
    CDSRect column(cursor.x, 0, cursor.x + 1, screen.y);
    crosshairArea.SetOrigin(cursor.x - size.x / 2, cursor.y - size.y / 2);
    crosshairArea.SetSize(size);

    app->GetBackBuffer()->BlitDispatch(&row, &savedRow, NULL, NULL);
    app->GetBackBuffer()->BlitDispatch(&column, &savedColumn, NULL, NULL);
    app->GetBackBuffer()->BlitDispatch(&crosshairArea, &savedCrosshair, NULL, NULL);
    app->CDSApp_AddDirtyRect(&row);
    app->CDSApp_AddDirtyRect(&column);
    app->CDSApp_AddDirtyRect(&crosshairArea);

    if (dotReady) {
        const IDSImage::Point& frame = dotAnimation->dimensions;
        CDSRect area(0, 0, 0, 0);
        SetDotOrigin(area, frame);
        const CDSRect::Corner& origin = area.TopLeft();
        area.SetCorner(origin.x + savedDot.dimensions.x, origin.y + savedDot.dimensions.y);
        app->GetBackBuffer()->BlitDispatch(&area, &savedDot, NULL, NULL);
        app->CDSApp_AddDirtyRect(&area);
        dotOffset = pendingOffset;
        hasPendingMove = false;
    }
}
// !FUNC 0x004249b0 END

// !FUNC 0x004250c0 BEGIN
void CDSPointArray::Resize(int size) {
    if (size > capacity) {
        points = static_cast<CDSImage::Point*>(
            DAT_004b7c94.Reallocate(points, size * sizeof(*points)));
        Construct(points + capacity, size - capacity);
        capacity = size;
    } else if (size < capacity) {
        points = static_cast<CDSImage::Point*>(
            DAT_004b7c94.Reallocate(points, size * sizeof(*points)));
        capacity = size;
    }
}
// !FUNC 0x004250c0 END

// !FUNC 0x004253d0 BEGIN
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
// !FUNC 0x00425450 END

// !FUNC 0x00425730 BEGIN
CGunMouse::~CGunMouse() {
    dotAnimation->Unsubscribe(this);
}
// !FUNC 0x00425730 END

// !FUNC 0x00425850 BEGIN
ClassRegEntry* CGunMouse::GetObjectClassTable() {
    return &DAT_004b393c;
}
// !FUNC 0x00425850 END

// !FUNC 0x00425860 BEGIN
// !FUNC 0x00425860 END

// !FUNC 0x00426060 BEGIN
CGunMouse::CGunMouse() {
    trail.Reserve(TrailLength);
    lastSampleMs = DAT_004b3bd8;
    dotOffset.Set(OriginX, OriginY);
    pendingOffset = dotOffset;

    IDSStorage* resources = static_cast<CDSApp*>(DAT_004b3b88)->resources;
    for (int i = 0; i < DotTrackCount; ++i) {
        CDSStreamReference<CDSFlxFile> track(
            static_cast<CDSFlxFile*>(resources->GetResource(DAT_004af900[i], 0)));
        track->CloseStream();
        player.AddTrackSource(track);
    }

    player.SetStopFrame(1);
    player.SetCurrentTrack(0, true);
    dotAnimation = player.GetFrame();
    dotAnimation->AddRef();
    dotAnimation->Subscribe(this);
    hasPendingMove = false;
    active = false;

    crosshair.AssignResource(resources->GetResource(CrosshairImage, NULL));
}
// !FUNC 0x00426060 END

// !FUNC 0x004262a0 BEGIN
// !FUNC 0x004262a0 END

// !FUNC 0x00426500 BEGIN
void* __cdecl CGunMouse::CreateObject() {
    return new CGunMouse;
}
// !FUNC 0x00426500 END

// !FUNC 0x0047c0b0 BEGIN
ClassRegEntry DAT_004b393c(CGunMouse::ClassId, &DAT_004b3b54, CGunMouse::CreateObject);
// !FUNC 0x0047c0b0 END

// !FUNC 0x0047e3f0 BEGIN
// !FUNC 0x0047e3f0 END
